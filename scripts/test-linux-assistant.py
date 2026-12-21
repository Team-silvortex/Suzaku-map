#!/usr/bin/env python3
"""Private JWM or Mutter, standalone panel, Assistant and a real GTK/IBus document."""
import ctypes as C
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("suzaku_app_qa", Path(__file__).with_name("test-linux-apps.py"))
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)  # Verify the fresh display, bus, socket and config before any input.
assert os.environ["SUZAKU_APP_QA_SUITE"] in ("assistant", "assistant-mutter")
mutter = os.environ["SUZAKU_APP_QA_SUITE"] == "assistant-mutter"
K = qa.IBus
frame = qa.companion_frame


def wm_windows(prop):
    value = subprocess.run(["xprop", "-root", prop], capture_output=True, text=True,
                           timeout=2, check=True).stdout
    return [int(item, 16) for item in re.findall(r"0x[0-9a-fA-F]+", value)]


def run():
    wm = None
    if not mutter:
        config = qa.root / "jwmrc"
        config.write_text('<JWM><FocusModel>click</FocusModel><Desktops width="1" height="1"/>'
                          '<WindowStyle><Width>1</Width><Height>20</Height></WindowStyle></JWM>')
        wm = qa.spawn(["jwm", "-f", str(config)])
    qa.wait(lambda: wm_windows("_NET_SUPPORTING_WM_CHECK"), "private reparenting WM")
    bus, x = qa.start()
    engine = "dev.suzaku.linux.ime"
    assert bus.set_global_engine(engine)
    assert not json.loads(qa.command("S"))["settings"]["llm_enabled"]
    panel = qa.spawn([str(qa.bins / "panel")], env=dict(
        os.environ, SUZAKU_LINUX_IME_MARKED_TEXT="1", SUZAKU_PANEL_SURFACE_DIAGNOSTICS="1"))
    panel_log = Path(qa.logs[-1].name)
    qa.wait(lambda: frame().get("viewport_settled"), "standalone panel", 25)
    main = x.window("Suzaku")
    assert main

    def client(title):
        # The WM owns the root frames. Resolve the real client, not its decoration.
        ids = [w for w in wm_windows("_NET_CLIENT_LIST") if title in x.title(w).lower()]
        assert len(ids) <= 1
        return ids[0] if ids else None

    def owned(window):
        assert (wm is None or wm.poll() is None) and panel.poll() is None
        return x.focused_within(window)

    x.x.XTranslateCoordinates.argtypes = [C.c_void_p, C.c_ulong, C.c_ulong, C.c_int, C.c_int,
                                          C.POINTER(C.c_int), C.POINTER(C.c_int), C.POINTER(C.c_ulong)]

    def point(source, px=0, py=0):
        # Ask this X server which root child actually receives a point.
        # A compositor can force an override-redirect surface above the frame
        # even after accepting a restack request.
        left, top, child = C.c_int(), C.c_int(), C.c_ulong()
        assert x.x.XTranslateCoordinates(x.display, source, x.root, px, py,
                                         C.byref(left), C.byref(top), C.byref(child))
        return left.value, top.value, child.value

    def panel_over(window, above):
        chain = x.focus_ancestry()
        if window not in chain or chain[-1] != x.root:
            return False
        if mutter and not above:
            px, py, _ = point(main)
            ax, ay, _ = point(window)
            pw, ph = frame()["size"]
            aw, ah = frame("Settings")["size"]
            left, right = max(px, ax), min(px + pw, ax + aw)
            top, bottom = max(py, ay), min(py + ph, ay + ah)
            return (left < right and top < bottom
                    and point(x.root, (left + right) // 2, (top + bottom) // 2)[2] == chain[-2])
        stack = [w for w, _ in x.windows()]
        return (main in stack and chain[-2] in stack
                and (stack.index(main) > stack.index(chain[-2])) == above)

    def key(window, symbol, modifiers=None):
        assert owned(window), "lost the private input destination"
        x.key(symbol, modifiers)

    def switch(source, target):
        key(source, K.KEY_F6)
        qa.wait(lambda: owned(target), "F6 target")

    def edit(*, exposed_edge=False):
        qa.wait(lambda: frame()["viewport_settled"], "settled standalone layout")
        f = frame()
        left, top, width, height = next(t["rect"] for t in f["controls"] if t["kind"] == "SeedInput")
        offset = 26 if exposed_edge else width / 2
        x.click(f["position"][0] + int(left + offset), f["position"][1] + int(top + height / 2))
        qa.wait(lambda: owned(main) and frame()["editor_focused"], "standalone editor")

    x.focus(main)
    edit()
    x.type("hel")
    qa.wait(lambda: frame()["seed"] == "hel", "local draft")
    key(main, K.KEY_Down)
    qa.wait(lambda: not frame()["editor_focused"] and any(
        t["kind"] == "Candidate(1)" for t in frame()["controls"]), "numbered cards")
    key(main, K.KEY_F6)
    qa.wait(lambda: (w := client("assistant")) and owned(w), "first Assistant focus")
    assistant = client("assistant")
    qa.wait(lambda: frame("Settings").get("assistant_editor") is False, "assistant controls")
    key(assistant, K.KEY_Tab)
    qa.wait(lambda: frame("Settings").get("assistant_editor"), "message field")
    key(assistant, K.KEY_slash)
    x.type("draft")
    key(assistant, K.KEY_Return)
    qa.wait(lambda: frame().get("assistant_status") == "Proposal ready", "local read proposal")
    if mutter:
        qa.wait(lambda: panel_over(assistant, False), "clickable assistant overlap")
        # The private 1024 × 768 display has room for an 80 px shift.
        # Verify the actual position as well as both sides of the moving edge.
        owner = x.focus_ancestry()[-2]
        left, top = frame("Settings")["position"]
        width, height = frame("Settings")["size"]
        row = point(main)[1] + frame()["size"][1] // 2

        def edges(first, last):
            return (point(x.root, left + 40, row)[2] == first
                    and point(x.root, left + width + 40, row)[2] == last)

        assert edges(owner, main)
        x.x.XMoveWindow.argtypes = [C.c_void_p, C.c_ulong, C.c_int, C.c_int]
        x.x.XResizeWindow.argtypes = [C.c_void_p, C.c_ulong, C.c_uint, C.c_uint]
        for offset, pair in [(80, (main, owner)), (0, (owner, main))]:
            x.x.XMoveWindow(x.display, assistant, left + offset, top)
            x.x.XSync(x.display, 0)
            qa.wait(lambda: point(assistant)[0] == left + offset and edges(*pair),
                    "assistant move updates both hit regions")
        for extra, last in [(80, owner), (0, main)]:
            x.x.XResizeWindow(x.display, assistant, width + extra, height)
            x.x.XSync(x.display, 0)
            qa.wait(lambda: frame("Settings")["size"] == [width + extra, height] and edges(owner, last),
                    "assistant resize updates the overlap")
        print("PASS: Xwayland input regions follow the focused assistant through moves and resizes")
    for _ in range(3):
        switch(assistant, main)
        if mutter:
            qa.wait(lambda: edges(main, main), "F6 restores the whole panel")
        key(main, K.KEY_2)
        qa.wait(lambda: frame()["seed"] != "hel", "first digit after F6")
        assert frame()["seed"] == "hello", "the digit became literal text"
        key(main, K.KEY_z, K.KEY_Control_L)
        qa.wait(lambda: frame()["seed"] == "hel", "undo the reversible choice")
        switch(main, assistant)
        qa.wait(lambda: panel_over(assistant, False), "unobscured Assistant")
    switch(assistant, main)
    key(main, K.KEY_2)
    qa.wait(lambda: frame()["seed"] == "hello", "adopt again")
    switch(main, assistant)
    switch(assistant, main)
    key(main, K.KEY_z, K.KEY_Control_L)
    qa.wait(lambda: frame()["seed"] == "hel", "undo survives F6")
    print("PASS: repeated F6, number adoption, undo across windows")

    # Exercise the first input immediately after an actual server focus change.
    # A later expose, pointer motion or key-up can mask a stalled X11 queue.
    def first_key(source, symbol, ready=None):
        assert owned(source)
        code = x.x.XKeysymToKeycode(x.display, symbol)
        assert code and x.xt.XTestFakeKeyEvent(x.display, code, 1, 0)
        x.x.XSync(x.display, 0)
        try:
            if ready is not None:
                qa.wait(ready, "action must be visible before key release", 0.3)
            else:
                time.sleep(0.012)
                assert owned(source), "F6 changed focus before release"
        finally:
            assert x.xt.XTestFakeKeyEvent(x.display, code, 0, 0)
            x.x.XSync(x.display, 0)

    def fast_switch(source, target):
        first_key(source, K.KEY_F6)
        end = time.monotonic() + 2
        while not owned(target):
            assert time.monotonic() < end, "F6 release needed another event"
            time.sleep(0.0006)

    for attempt in range(16):
        fast_switch(main, assistant)
        if attempt % 2:
            time.sleep(0.012)
            first_key(assistant, K.KEY_Tab, lambda: frame("Settings").get("assistant_editor"))
        fast_switch(assistant, main)
        time.sleep(0.012)
        first_key(main, K.KEY_2, lambda: frame()["seed"] == "hello")
        key(main, K.KEY_z, K.KEY_Control_L)
        qa.wait(lambda: frame()["seed"] == "hel", "rapid switch undo")
    print("PASS: immediate F6 return, Tab and numbered choice without a wake-up key")
    assert panel_log.read_text().count("Suzaku presentation: dedicated XCB connection") >= 2, (
        "both X11 surfaces must use a connection separate from input")

    # With an overlapping assistant, use the exposed left edge of the panel.
    # A WM may still consider Assistant active and ignore a second WM request.
    switch(main, assistant)
    qa.wait(lambda: panel_over(assistant, False), "overlapping assistant")
    edit(exposed_edge=True)
    switch(main, assistant)
    switch(assistant, main)
    print("PASS: F6 after a pointer handoff")

    # Keep a distinct local draft and an interior caret while the same panel
    # temporarily displays the GTK application's native composition.
    edit()
    key(main, K.KEY_End)
    x.type("lo")
    qa.wait(lambda: frame()["seed"] == "hello", "standalone hello")
    key(main, K.KEY_Left)
    switch(main, assistant)
    switch(assistant, main)
    document = qa.root / "assistant-fixture.txt"
    document.write_text("")
    editor = qa.spawn(["gnome-text-editor", "--standalone", str(document)])
    qa.wait(lambda: client(document.name), "private GTK document")
    target = client(document.name)
    x.focus(target)
    qa.settle_input(bus, x, target)
    qa.prepare_editor(x, document)
    assert owned(target) and editor.poll() is None
    x.type("hel")
    qa.wait(lambda: qa.seed_is("hel"), "public native composition")

    def current_page(seed):
        f = frame()
        return (qa.seed_is(seed) and f["viewport_settled"] and f["native_page"] and f["seed"] == seed
                and f["native_context"] == qa.watch.latest["context"]
                and f["native_revision"] == qa.watch.latest["revision"]
                and panel_over(target, True))

    def strip_button(authorize):
        assert owned(target) and panel_over(target, True)
        f = frame()
        left, top = f["position"]
        width, height = f["size"]
        # Fresh profile at 100% scale. The strip has a fixed height of 42.
        x.click(left + (width - 96 if authorize else 50), top + height - 21)

    qa.wait(lambda: current_page("hel"), "visible popup over its editor")
    strip_button(False)
    assert owned(target) and qa.seed_is("hel"), "reopening interrupted native input"
    qa.wait(lambda: current_page("hel"), "retained composition after opening Assistant")
    assert frame()["assistant_status"] == "Proposal ready"
    strip_button(True)
    qa.wait(lambda: frame().get("assistant_status") == "Operation confirmed", "one-shot draft read")
    assert owned(target) and qa.seed_is("hel")
    qa.save_document(x, document, "")
    qa.choose_number(x, "hello")
    assert owned(target)
    x.type(" world")
    qa.wait(lambda: qa.seed_is("hello world"), "continue in GTK")
    qa.save_document(x, document, "")
    qa.commit(x)
    qa.save_document(x, document, "hello world\n")
    print("PASS: visible native candidates, one-shot authorization, explicit GTK commit")

    qa.wait(lambda: frame()["viewport_settled"] and not frame()["seed"], "empty native panel")
    strip_button(False)
    qa.wait(lambda: owned(assistant) and panel_over(assistant, False), "revisit the confirmed operation")
    switch(assistant, main)
    qa.wait(lambda: frame()["editor_focused"] and frame()["seed"] == "hello", "original local draft")
    key(main, K.KEY_2)
    qa.wait(lambda: frame()["seed"] == "hell2o", "literal digit at original caret")
    assert document.read_text() == "hello world\n"
    print("PASS: assistant returns to the parked standalone caret without changing GTK text")

    # Reuse both windows. Each new composition must come forward even if the
    # app retains its previous input context. Never select from a stale page.
    x.focus(target)
    qa.settle_input(bus, x, target)
    qa.clear_document(x, document)
    saved = ""
    for language, raw, choice in [
        ("en", "please sen", "please send me the details."),
        ("zh-Hans", "hui yi", "会议什么时候开始？"),
        ("ja", "nihongo", "日本語"),
        ("en", "hel", "hello"),
    ]:
        assert owned(target) and qa.seed_is("")
        if qa.watch.latest["language"] != language:
            previous = qa.watch.latest["revision"]
            assert json.loads(qa.command("L" + language))["ok"]
            qa.wait(lambda: qa.watch.latest["revision"] > previous
                    and qa.watch.latest["language"] == language and qa.seed_is(""),
                    "language applied between drafts")
        x.type(raw)
        qa.wait(lambda: current_page(raw), "fresh " + language + " page")
        qa.choose_number(x, choice)
        qa.wait(lambda: current_page(choice), "adopted choice above GTK")
        key(target, K.KEY_BackSpace)
        qa.wait(lambda: current_page(raw), "undo restores the exact spelling")
        qa.choose_number(x, choice)
        qa.wait(lambda: current_page(choice), "second adoption displayed")
        qa.save_document(x, document, saved)
        assert owned(target) and qa.seed_is(choice)
        qa.commit(x)
        saved = saved.removesuffix("\n") + choice + "\n"
        qa.save_document(x, document, saved)
    assert owned(target) and document.read_text() == "please send me the details.会议什么时候开始？日本語hello\n"
    print("PASS: EN/ZH/JA/EN pages stay above GTK through repeated adoption, undo and exact commits")

    qa.wait(lambda: frame()["viewport_settled"] and not frame()["seed"], "settled after Enter")
    strip_button(False)
    qa.wait(lambda: owned(assistant) and panel_over(assistant, False), "reopened assistant")
    key(assistant, K.KEY_Escape)
    # The editor title also contains "assistant". Match the actual client IDs.
    qa.wait(lambda: assistant not in (ids := wm_windows("_NET_CLIENT_LIST")) and target in ids,
            "assistant closed, GTK editor still open")
    if mutter:
        qa.wait(lambda: "No window shape defined" in subprocess.check_output(
            ["xwininfo", "-shape", "-id", str(main)], text=True, timeout=2), "default panel shape")
    assert document.read_text() == saved
    print("PASS: Escape closes only Assistant and restores the panel without another GTK edit")


if __name__ == "__main__":
    try:
        run()
    except Exception:
        qa.diagnose()
        raise
    finally:
        qa.close()
