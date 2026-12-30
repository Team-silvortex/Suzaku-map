#!/usr/bin/env python3
"""Exercise the standalone panel's real model path on a private X11 display."""
import ctypes as C
import importlib.util
import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import sys
import threading
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "suzaku_app_qa", Path(__file__).with_name("test-linux-apps.py"))
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)  # Enforce the private display, session, socket and config.
assert os.environ["SUZAKU_APP_QA_SUITE"] == "panel-wait"
from fixtures.candidate_wait import LONG_EN_ENDINGS, LONG_EN_SEED

K = qa.IBus
SEED = "Please don't publish this until "
CHOICE = SEED + "I've reviewed and approved the final version."


class PanelServer(ThreadingHTTPServer):
    # Join the handlers on close and surface their assertions to the test.
    daemon_threads = False

    def handle_error(self, _request, _address):
        self.errors.append(sys.exc_info()[1])


class Reply(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_POST(self):
        self.connection.settimeout(2)
        assert self.path == "/v1/chat/completions" and "Authorization" not in self.headers
        n = int(self.headers["Content-Length"])
        assert 0 < n <= 16384
        body = json.loads(self.rfile.read(n))
        assert body["model"] == "synthetic-panel" and not body["stream"]
        request = json.loads(body["messages"][1]["content"])
        seed = request["raw_composition"]
        self.server.requests.append(seed)
        assert seed in (SEED, SEED + "i", LONG_EN_SEED)
        assert request["local_conversion"] == seed and not request["committed_context"]
        delayed = seed == self.server.held
        answer = seed + "stale answer" if delayed else CHOICE
        if delayed:
            assert self.server.release.wait(4), "fixture did not release the delayed response"
        if seed == LONG_EN_SEED:
            assert '"continuations"' in body["messages"][0]["content"]
            content = json.dumps({"continuations": LONG_EN_ENDINGS})
        else:
            content = json.dumps({"candidates": [answer]})
        payload = json.dumps({"choices": [{"message": {"content": content}}]}).encode()
        try:
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)
        except (BrokenPipeError, ConnectionResetError):
            assert delayed, "unexpected cancellation of an immediate answer"
        if delayed:
            self.server.answered.set()


def check(model):
    _bus, x = qa.start()
    path = qa.root / "ime.json"
    assert not path.is_symlink()
    initial = json.loads(qa.command("S"))["settings"]
    assert not initial["llm_enabled"] and initial.get("llm_api_key_env") is None
    path.write_text(json.dumps(dict(
        initial, language="en", llm_enabled=True, llm_scope="local", llm_cloud_consent=False,
        llm_protocol="chat-completions-low", llm_completion_mode="deep", llm_model="synthetic-panel",
        llm_endpoint=f"http://127.0.0.1:{model.server_port}/v1/chat/completions")))
    assert json.loads(qa.command("R"))["ok"]
    # Exercise a ready marked-text bridge even on a machine without registration.
    panel = qa.spawn([str(qa.bins / "panel")], env=dict(os.environ, SUZAKU_LINUX_IME_MARKED_TEXT="1"))
    frame = qa.companion_frame
    qa.wait(lambda: frame().get("viewport_settled"), "first panel frame", 25)
    window = x.window("Suzaku")
    assert window
    x.focus(window)

    def owned(target=window):
        assert panel.poll() is None and x.focused_within(target), "lost the private panel"

    def click(kind, target=window):
        surface = "Main" if target == window else "Settings"
        qa.wait(lambda: (f := frame(surface)).get("viewport_settled") and
                any(t["kind"] == kind for t in f["controls"]), f"{surface} presents {kind}")
        owned(target)
        f = frame(surface)
        left, top, width, height = next(t["rect"] for t in f["controls"] if t["kind"] == kind)
        x.click(f["position"][0] + int(left + width / 2), f["position"][1] + int(top + height / 2))

    def key(symbol, modifier=None):
        owned()
        x.key(symbol, modifier)

    def hold_down():
        # Server-generated repeats on this fixture's Xvfb only. The first Down
        # leaves editing. No repeat of that press should select a sentence.
        owned()
        x.x.XkbSetAutoRepeatRate.argtypes = [C.c_void_p, C.c_uint, C.c_uint, C.c_uint]
        x.x.XkbSetAutoRepeatRate.restype = C.c_int
        assert x.x.XkbSetAutoRepeatRate(x.display, 0x100, 250, 40)
        code = x.x.XKeysymToKeycode(x.display, K.KEY_Down)
        assert code
        try:
            assert x.xt.XTestFakeKeyEvent(x.display, code, 1, 0)
            x.x.XSync(x.display, 0)
            time.sleep(.61)
            owned()
        finally:
            assert x.xt.XTestFakeKeyEvent(x.display, code, 0, 0)
            x.x.XSync(x.display, 0)

    def spelling(text):
        qa.wait(lambda: frame().get("seed") == text, "exact standalone spelling")

    def chosen_page():
        f = frame()
        return f["seed"] == SEED and f["viewport_settled"] and second_card(f)

    def second_card(f):
        return any(t["kind"] == "Candidate(1)" for t in f["controls"])

    def open_model_settings():
        click("SettingsToggle")
        title = "Suzaku · Panel Settings"
        qa.wait(lambda: x.window(title), "owned settings")
        settings = x.window(title)
        x.focus(settings)
        click("SetSettingsCategory(Model)", settings)
        return settings

    def enable(settings, value):
        click(f"SetLlmEnabled({str(value).lower()})", settings)
        qa.wait(lambda: json.loads(qa.command("S"))["settings"]["llm_enabled"] == value,
                "prediction toggle acknowledged by the host")

    click("SeedInput")
    qa.wait(lambda: frame()["editor_focused"] and not frame()["seed"], "empty editor ready")
    # An accidental Down before the first letter has no choices to enter.
    key(K.KEY_Down)
    for index, char in enumerate(SEED, 1):
        owned()
        x.type(char)
        spelling(SEED[:index])
    qa.wait(chosen_page, "second candidate after a pause")
    key(K.KEY_Escape)
    key(K.KEY_Tab)
    qa.wait(lambda: not frame()["input_expanded"] and chosen_page(), "collapsed view")
    key(K.KEY_2)
    spelling(CHOICE)
    key(ord("z"), K.KEY_Control_L)
    qa.wait(chosen_page, "restored choice")
    time.sleep(.6)
    assert chosen_page()
    print("OBSERVED: requests through first undo", len(model.requests), flush=True)
    key(K.KEY_Tab)
    qa.wait(lambda: frame()["input_expanded"] and chosen_page(), "expanded view")
    click("InputModesToggle")
    qa.wait(lambda: not frame()["input_expanded"] and chosen_page(), "pointer fold")
    key(K.KEY_2)
    qa.wait(lambda: frame()["seed"] != SEED, "number press after folding")
    assert frame()["seed"] == CHOICE, "fold returned focus to the editor and inserted a digit"
    key(ord("z"), K.KEY_Control_L)
    qa.wait(chosen_page, "restored choice after pointer fold")
    key(K.KEY_Tab)
    qa.wait(lambda: frame()["input_expanded"] and chosen_page(), "expanded keyboard")
    click("SeedInput")
    hold_down()
    qa.wait(lambda: not frame()["input_expanded"] and chosen_page(),
            "Down must enter numbered choices in one action")
    assert frame()["draft"] == SEED, "held Down selected a suggestion without a new press"
    key(K.KEY_Down)
    qa.wait(lambda: frame()["draft"] == CHOICE, "fresh Down selects the next choice")
    key(K.KEY_Up)
    qa.wait(lambda: frame()["draft"] == SEED, "fresh Up selects the original spelling")
    key(K.KEY_2)
    spelling(CHOICE)
    key(ord("z"), K.KEY_Control_L)
    qa.wait(chosen_page, "restored choice after Down")
    time.sleep(.6)
    assert model.requests == [SEED], "duplicate request for the same panel draft"
    print("PASS: one request across three adoptions and undos with Tab, pointer and Down")

    key(K.KEY_Tab)
    qa.wait(lambda: frame()["input_expanded"] and chosen_page(), "expanded keyboard for editor")
    click("SeedInput")
    click("InputModesToggle")
    qa.wait(lambda: not frame()["input_expanded"] and chosen_page(), "fold while editing")
    assert frame()["editor_focused"]
    # Only plain Down enters the numbered view. Shift+Down cannot turn
    # the next typed digit into adoption of the visible second choice.
    key(K.KEY_Down, K.KEY_Shift_L)
    key(ord("2"))
    spelling(SEED + "2")
    assert frame()["editor_focused"]
    print("PASS: Down on an empty editor and Shift+Down with choices preserve typing")
    key(K.KEY_BackSpace)
    spelling(SEED)
    key(ord("i"))
    spelling(SEED + "i")
    qa.wait(lambda: SEED + "i" in model.requests, "slow request in flight")
    started = time.monotonic()
    key(K.KEY_BackSpace)
    spelling(SEED)
    key(ord("2"))
    spelling(SEED + "2")
    elapsed = time.monotonic() - started
    assert not model.answered.is_set()
    model.release.set()
    qa.wait(model.answered.is_set, "retired request released")
    print(f"OBSERVED: Backspace and literal digit during a held reply in {elapsed * 1000:.1f} ms")
    assert frame()["seed"] == SEED + "2"
    key(K.KEY_BackSpace)
    spelling(SEED)
    qa.wait(chosen_page, "current page after cancellation")
    time.sleep(.55)
    assert model.requests == [SEED, SEED + "i", SEED], "stale or duplicate draft"
    assert chosen_page()
    key(K.KEY_Down)
    key(K.KEY_2)
    spelling(CHOICE)
    print("PASS: input, literal digit, deletion and current choices while retiring a slow reply")
    key(ord("z"), K.KEY_Control_L)
    qa.wait(chosen_page, "the last choice is still reversible")
    settings = open_model_settings()
    enable(settings, False)
    qa.wait(lambda: (f := frame())["seed"] == SEED and f["viewport_settled"] and
            not second_card(f), "provider row retired")
    owned(settings)
    x.key(K.KEY_Escape)
    x.focus(window)
    click("SeedInput")
    key(ord("i"))
    spelling(SEED + "i")
    time.sleep(.65)
    assert model.requests == [SEED, SEED + "i", SEED]
    print("PASS: switching suggestions off keeps the draft and stops further sends")

    # This exact seed has one local card, so a transient second one exposes
    # a late answer even if a later frame would hide it before the final check.
    key(K.KEY_BackSpace)
    spelling(SEED)
    model.held = SEED
    model.release.clear()
    model.answered.clear()
    settings = open_model_settings()
    enable(settings, True)
    qa.wait(lambda: len(model.requests) == 4, "request on explicit re-enable")
    enable(settings, False)
    frame_count = len(list(qa.companion_frames()))
    model.release.set()
    qa.wait(model.answered.is_set, "response after disable")
    owned(settings)
    x.key(K.KEY_Escape)
    x.focus(window)
    # Identical frames are coalesced. Exercise a real layout change without
    # changing the spelling so that the observation has a definite end.
    key(K.KEY_Tab)
    qa.wait(lambda: frame()["input_expanded"], "expanded after disabling")
    key(K.KEY_Tab)
    qa.wait(lambda: not frame()["input_expanded"] and frame()["viewport_settled"],
            "returned to the original draft after disabling")
    time.sleep(.55)
    frames = list(qa.companion_frames())
    assert 0 < frame_count < len(frames)
    assert all(f["seed"] == SEED and not second_card(f) for f in frames[:-frame_count])
    assert model.requests == [SEED, SEED + "i", SEED, SEED]
    print("PASS: no late card after disabling suggestions while waiting")

    # The folded panel accepts caret keys even outside its editor. Without
    # an explicit selection, Space and Backspace must use the same position.
    click("SeedInput")
    qa.wait(lambda: frame()["editor_focused"], "offline editor ready")
    key(K.KEY_End)
    key(K.KEY_Down)
    qa.wait(lambda: not frame()["editor_focused"], "offline candidate view")
    key(K.KEY_Left)
    key(K.KEY_Left)
    key(K.KEY_space)
    qa.wait(lambda: frame()["seed"] != SEED, "space inside the draft")
    assert frame()["seed"] == SEED[:-2] + " " + SEED[-2:], "Space ignored the caret"
    key(K.KEY_BackSpace)
    spelling(SEED)
    print("PASS: candidate-mode Space and Backspace agree at a mid-draft caret")

    # Replace the draft while offline. Before a reply arrives the local
    # page can already show four choices, so wait for an actual ready frame.
    def long_page(*, editing=False):
        f = frame()
        return (f["seed"] == f["draft"] == LONG_EN_SEED and not f["input_expanded"] and
                f["editor_focused"] == editing and
                f["viewport_settled"] and f["panel_prediction"] == "Ready" and
                any(t["kind"] == "Candidate(3)" for t in f["controls"]))

    click("SeedInput")
    key(K.KEY_End)
    for remaining in reversed(range(len(SEED))):
        key(K.KEY_BackSpace)
        spelling(SEED[:remaining])
    for index, char in enumerate(LONG_EN_SEED, 1):
        owned()
        x.type(char)
        spelling(LONG_EN_SEED[:index])
    key(K.KEY_Escape)
    assert len(model.requests) == 4
    settings = open_model_settings()
    enable(settings, True)
    owned(settings)
    x.key(K.KEY_Escape)
    x.focus(window)
    qa.wait(lambda: long_page(editing=True), "received four cards and returned to editing")
    # Returning from Settings focuses the editor, where a digit is literal.
    # Down transfers keyboard control without adopting a suggestion.
    key(K.KEY_Down)
    qa.wait(long_page, "Down transfers focus to the choices without changing the draft")
    widths = [t["rect"][2] for t in frame()["controls"] if t["kind"].startswith("Candidate(")]
    assert len(widths) == 4 and min(widths) > 0 and max(widths) - min(widths) <= 2
    for index, ending in enumerate(LONG_EN_ENDINGS):
        key(K.KEY_3 + index)
        spelling(LONG_EN_SEED + ending)
        key(ord("z"), K.KEY_Control_L)
        qa.wait(long_page, "undo restores both full sentences")
    time.sleep(.6)
    assert long_page() and model.requests == [SEED, SEED + "i", SEED, SEED, LONG_EN_SEED]
    print("PASS: folded cards 3 and 4 adopt different full sentences and undo without resending")


try:
    with PanelServer(("127.0.0.1", 0), Reply) as model:
        model.requests = []
        model.errors = []
        model.held = SEED + "i"
        model.release = threading.Event()
        model.answered = threading.Event()
        worker = threading.Thread(target=model.serve_forever, daemon=True)
        worker.start()
        try:
            check(model)
        finally:
            model.release.set()
            model.shutdown()
            worker.join()
    if model.errors:
        raise model.errors[0]
finally:
    qa.close()
