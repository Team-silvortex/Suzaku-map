"""Exercise cloud deadlines through the private GTK3, IBus and panel fixture.

All listeners are on loopback. A stalled TLS route and a proxy marker test
waiting. A local HTTP fixture separately replays fixed candidate payloads.
No provider credentials or external DNS needed.
"""

import json
from http.server import BaseHTTPRequestHandler, HTTPServer
import os
from pathlib import Path
import select
import socket
import time
from unittest.mock import patch


LONG_EN_SEED = ("The figures in the last two columns still disagree.  Please don't send "
                "the report to the client until we've had a chance to ")
LONG_EN_ENDINGS = ("reconcile the discrepancies and confirm the figures are correct.",
                   "review the numbers and resolve the differences.")


def listener():
    server = socket.socket()
    server.bind(("127.0.0.1", 0))
    server.listen(8)
    server.setblocking(False)
    return server


def readable(stream):
    return bool(select.select([stream], [], [], 0)[0])


def start(qa):
    assert os.environ["SUZAKU_APP_QA_SUITE"] == "cloud-wait"
    marker = listener()
    url = f"http://127.0.0.1:{marker.getsockname()[1]}"
    # Only the isolated host needs to inherit these test settings.
    environment = {name: url for name in ("HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY")}
    environment["NO_PROXY"] = ""
    environment.update({key.lower(): value for key, value in environment.items()})
    try:
        with patch.dict(os.environ, environment):
            bus, x = qa.start()
        return marker, bus, x
    except BaseException:
        marker.close()
        raise


def run(app, marker):
    qa = app.qa
    path = Path(os.environ["SUZAKU_IME_CONFIG"])
    assert path == qa.root / "ime.json" and not path.is_symlink()
    assert app.owned_focus() and app.seed_is("") and not app.insertions
    app.language("en")
    initial = json.loads(qa.command("S"))["settings"]
    assert not initial["llm_enabled"] and initial.get("llm_api_key_env") is None

    def configure(mode="standard", fixed=None, consent=True):
        assert app.seed_is("") and not app.insertions
        settings = dict(initial, llm_scope="cloud", llm_enabled=True, llm_cloud_consent=consent,
                        llm_model="synthetic-wait", llm_protocol="openai-compatible",
                        llm_endpoint=endpoint, llm_completion_mode=mode)
        settings.pop("llm_timeout_ms", None)
        if fixed is not None:
            settings["llm_timeout_ms"] = fixed
        path.write_text(json.dumps(settings))
        reply = json.loads(qa.command("R"))
        assert reply["ok"]
        saved = reply["settings"]
        assert saved["llm_endpoint"] == endpoint and saved["llm_cloud_consent"] == consent
        assert saved.get("llm_timeout_ms") == fixed
        assert saved.get("llm_completion_mode", "standard") == mode
        app.stable(lambda: app.seed_is(""), "configuration change altered the empty draft")

    def exercise(seed, budget, *, paced=False, deep=False):
        for index, letter in enumerate(seed):
            if paced and index:
                app.stable(lambda: app.seed_is(seed[:index]), "draft changed between edits", .14)
            started = time.monotonic()
            app.key(ord(letter), expect=seed[:index + 1])
        pending = "deep_pending" if deep else "pending"
        app.wait(lambda: qa.watch.latest.get("prediction") == pending and app.page_ready(),
                 "settled local page during the model wait")
        app.check_page(qa.companion_frame())
        rows = qa.watch.latest["candidates"]
        assert rows and all(row["source"] == "local" for row in rows)
        app.wait(lambda: readable(route) or readable(marker), "one TLS connection")
        assert not readable(marker), "unexpected proxy hop"
        stream, _ = route.accept()
        with stream:
            stream.setblocking(False)
            app.wait(lambda: readable(stream), "TLS ClientHello")
            assert stream.recv(16384).startswith(b"\x16\x03")
            connected = time.monotonic()

            def closed():
                if not readable(stream):
                    return False
                try:
                    return not stream.recv(16384)
                except ConnectionResetError:
                    return True

            if budget is None:
                app.key(app.IBus.KEY_Escape, expect="")
            else:
                app.wait(lambda: qa.watch.latest.get("prediction") == "timeout",
                         "stalled handshake exceeded the prediction wait", timeout=budget + 1)
                assert time.monotonic() - started >= budget
                assert app.seed_is(seed) and qa.watch.latest["candidates"] == rows
                app.wait(app.page_ready, "local rows after timeout")
                app.check_page(qa.companion_frame())
            app.wait(closed, "socket stayed open after cancellation or timeout", timeout=1)
            elapsed = time.monotonic() - connected
        if budget is not None:
            app.cancel()
        app.stable(lambda: app.seed_is("") and not readable(route) and not readable(marker),
                   "stale draft, automatic replay or extra proxy hop")
        assert not app.insertions
        print(f"PASS: {pending}, budget={budget}, handshake wait={elapsed * 1000:.0f} ms")

    with listener() as route:
        endpoint = f"https://127.0.0.1:{route.getsockname()[1]}/v1/chat/completions"
        configure(consent=False)
        app.type_text("hel")
        app.stable(lambda: app.seed_is("hel") and not readable(route) and not readable(marker),
                   "cloud connection without consent", .5)
        app.cancel()
        configure()
        exercise("planning", 4, paced=True)
        exercise("hello", None)
        configure("deep")
        exercise("please ", 5, deep=True)
        configure(fixed=500)
        exercise("hel", .5)
    print("PASS: private cloud waits, cancellation, local fallback and no extra connections")
    check_replayed_choices(app, marker, path, initial)


def check_shared_choices(app, model, marker, configure, enter):
    """Use the same replies and intended edits as the Android keyboard."""
    path = Path(__file__).resolve().parents[2] / "tests/fixtures/typing/hybrid.json"
    samples = json.loads(path.read_text(encoding="utf-8"))
    assert {key: len(group) for key, group in samples.items()} == {"zh-Hans": 5, "ja": 3, "en": 2}
    watch = app.qa.watch
    for language, group in samples.items():
        for seed, case in group.items():
            configure(language, "standard")
            enter(seed)
            app.wait(lambda: app.seed_is(seed) and readable(model), "shared replay request")
            app.page(0)
            local = watch.latest["candidates"]
            assert local and all(row["source"] == "local" for row in local)
            model.choices = case["replies"]
            model.handle_request()
            assert len(model.inputs) == 1 and model.inputs[0]["raw_composition"] == seed
            app.wait(lambda: watch.latest.get("prediction") in ("received", "no_candidates"),
                     "settled shared reply")
            frame = app.page(0)
            rows = watch.latest["candidates"]
            assert app.seed_is(seed) and rows[0] == local[0] and not app.insertions
            texts = [row["text"] for row in rows]
            target = case["adopt"]
            assert len(texts) == len(set(texts)) and target in texts, (language, seed, target)
            rank = texts.index(target)
            if target not in model.choices:
                assert rows[rank]["source"] == "local"
            if rank >= 6:
                app.pointer(frame, frame["native_page"]["next"])
                frame = app.page(6)
            tile = next(item for item in frame["native_page"]["candidates"] if item["index"] == rank)
            assert tile["text"] == target
            app.pointer(frame, tile["rect"])
            app.finish(target)
            assert len(model.inputs) == 1 and not readable(model) and not readable(marker)
            print(f"PASS: shared {language}/{seed} via {rows[rank]['source']}, one GTK insertion")


def check_replayed_choices(app, marker, path, initial):
    """Replay fixed answers in the private TextView, including a pause after adoption."""
    qa = app.qa

    class ReplayServer(HTTPServer):
        before_reply = None
        endings = False

        def handle_error(self, _request, _address):
            raise  # Assertions in the synchronous request handler must fail the run.

    class Reply(BaseHTTPRequestHandler):
        def log_message(self, *_args):
            pass

        def do_POST(self):
            self.connection.settimeout(2)
            assert self.path == "/v1/chat/completions" and "Authorization" not in self.headers
            length = int(self.headers["Content-Length"])
            assert 0 < length <= 16384
            body = json.loads(self.rfile.read(length))
            assert body["model"] == "synthetic-replay" and not body["stream"]
            self.server.inputs.append(json.loads(body["messages"][1]["content"]))
            field = "continuations" if self.server.endings else "candidates"
            assert f'"{field}"' in body["messages"][0]["content"]
            content = json.dumps({field: self.server.choices}, ensure_ascii=False)
            raw = json.dumps({"choices": [{"message": {"content": content}}]}).encode()
            if self.server.before_reply:
                self.server.before_reply()
            try:
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)
            except (BrokenPipeError, ConnectionResetError):
                if not self.server.before_reply:
                    raise

    # Standard corroborates the local word. Deep replies have to add content
    # after the exact literal or converted prefix. Keep the original empty hit.
    cases = [
        ("en", "standard", "Could you  resche", "Could you  resche",
         ["Could you  reschedule", "Could you  reschedule our meeting?"], 1),
        # A complete local reading is one possible interpretation. A model
        # alternative must survive numbered adoption, undo and Enter.
        ("zh-Hans", "standard", "mingtianxiawuqu", "明天下午去",
         ["明天下午取", "明天下午去一趟"], 0),
        ("ja", "standard", "ohayou", "おはよう",
         ["お早う", "おはようございます"], 0),
        ("en", "deep", "Please don't publish this until ", "Please don't publish this until ",
         ["Please don't publish this until I've approved it.",
          "Please don't publish this until I give you the go-ahead."], 0),
        ("zh-Hans", "deep", "mingtiankaihui", "明天开会", ["明天开会。"], None),
        ("zh-Hans", "deep", "mingtiankaihui", "明天开会",
         ["明天开会的具体安排是怎样的？", "明天开会主要讨论哪些内容？"], 0),
        ("ja", "deep", "ashitanokaigi", "明日の会議",
         ["明日の会議について、詳細を確認したいと思います。", "明日の会議は、予定どおり開催されます。"], 0),
    ]
    # Separate from the five provider samples. A user may read the chosen
    # sentence long enough for a continuation of that new draft to arrive.
    review = ("ja", "deep", "ashitanokaigi", "明日の会議", ["明日の会議について確認したい"], 0)
    # Hold the old reply while returning to the very same pinyin. An equality
    # check on spelling alone would accept a late answer for the old revision.
    replace = ("zh-Hans", "deep", "mingtiankaihui", "明天开会",
               ["明天开会的时间和地点确定了吗？", "明天开会主要讨论哪些议题？"], 0)
    stale = "明天开会这一条已经过期。"

    def rewrite_last_key(spelling):
        start = time.monotonic()
        app.key(app.IBus.KEY_BackSpace, expect=spelling[:-1], burst=True)
        app.key(ord(spelling[-1]), expect=spelling, burst=True)
        app.expect_unchanged_buffer()
        assert qa.watch.latest.get("prediction") == "deep_pending"
        print(f"OBSERVED: Backspace and retype during a held reply in {(time.monotonic() - start) * 1000:.1f} ms")

    with ReplayServer(("127.0.0.1", 0), Reply) as model:
        model.timeout = 2
        endpoint = f"http://127.0.0.1:{model.server_port}/v1/chat/completions"

        def configure(language, mode, protocol="openai-compatible"):
            assert app.owned_focus() and app.seed_is("") and not app.insertions
            app.language(language)
            settings = dict(initial, language=language, llm_scope="local", llm_enabled=True,
                            llm_cloud_consent=False, llm_protocol=protocol,
                            llm_endpoint=endpoint, llm_model="synthetic-replay",
                            llm_completion_mode=mode, llm_timeout_ms=5000)
            path.write_text(json.dumps(settings))
            assert json.loads(qa.command("R"))["ok"]
            model.inputs, model.endings = [], False

        def enter(seed):
            # Use the fixture's shifted-key path for uppercase initials. Check
            # focus and exact spelling at every apostrophe and separator too.
            for length, char in enumerate(seed, 1):
                app.expect_unchanged_buffer()
                app.x.type(char)
                app.wait(lambda: app.seed_is(seed[:length]), "exact replay spelling")

        def retire_reply(seed, prefix, local, obsolete):
            # Replay a valid response for an earlier revision with exactly
            # the current spelling. The server only releases it after retyping.
            count = len(model.inputs)
            first_frame = len(qa.watch.frames)
            model.before_reply = lambda: rewrite_last_key(seed)
            model.choices = [obsolete]
            model.handle_request()
            assert len(model.inputs) == count + 1 and model.inputs[-1]["raw_composition"] == seed
            assert model.inputs[-1]["local_conversion"] == prefix
            model.before_reply = None
            app.wait(lambda: app.seed_is(seed) and readable(model), "replacement request")
            app.page(0)
            assert qa.watch.latest["candidates"] == local
            assert qa.watch.latest.get("prediction") == "deep_pending"
            return first_frame

        for case in [*cases, review, replace]:
            language, mode, seed, prefix, choices, pick = case
            configure(language, mode)
            enter(seed)
            app.wait(lambda: app.seed_is(seed) and readable(model), "replay request")
            app.page(0)
            local = qa.watch.latest["candidates"]
            assert all(row["source"] == "local" for row in local)
            if case == replace:
                first_frame = retire_reply(seed, prefix, local, stale)
            model.choices = choices
            model.handle_request()
            assert len(model.inputs) == (2 if case == replace else 1)
            assert model.inputs[-1]["raw_composition"] == seed
            assert model.inputs[-1]["local_conversion"] == prefix
            status = "received" if pick is not None else "no_candidates"
            app.wait(lambda: qa.watch.latest.get("prediction") == status, "settled replay")
            app.page(0)
            ranked = qa.watch.latest["candidates"]
            assert app.seed_is(seed) and ranked[0] == local[0]
            if pick is None:
                assert ranked == local
                app.cancel()
                print("PASS: punctuation alone kept the original conversion and local page")
            else:
                sentence = choices[pick]
                slot = next(i for i, row in enumerate(ranked[:6])
                            if row["text"] == sentence and row["source"] == "model" and row["kind"] == "sentence")
                def adopt():
                    app.key(app.IBus.KEY_1 + slot, expect=sentence)
                    app.expect_unchanged_buffer()
                    # The spelling can be correct even if a decoder rewrites
                    # the primary candidate that Enter would actually send.
                    frame = qa.watch.latest
                    assert frame["candidates"][frame["selected"]]["text"] == sentence

                adopt()
                if case == review:
                    follow_up = sentence + "です。"
                    model.choices = [follow_up]
                    app.wait(lambda: readable(model), "request for the newly adopted draft")
                    model.handle_request()
                    assert len(model.inputs) == 2
                    assert model.inputs[1]["raw_composition"] == sentence
                    assert model.inputs[1]["local_conversion"] == sentence
                    app.wait(lambda: any(row["text"] == follow_up and row["source"] == "model"
                                         for row in qa.watch.latest["candidates"]),
                             "missing continuation of the adopted draft")
                    app.page(0)
                    assert app.seed_is(sentence)
                    app.expect_unchanged_buffer()
                started = time.monotonic()
                app.key(app.IBus.KEY_BackSpace, expect=seed)
                app.page(0)
                elapsed = time.monotonic() - started
                app.stable(lambda: qa.watch.latest["candidates"] == ranked and
                           qa.watch.latest.get("prediction") == "received" and not readable(model),
                           "undo changed the page or repeated a request", .52)
                adopt()
                app.key(app.IBus.KEY_Return)
                app.finish(sentence)
                if case == replace:
                    assert all(row["text"] != stale for frame in qa.watch.frames[first_frame:]
                               for row in frame["candidates"]), "retired answer appeared on a native page"
                assert len(model.inputs) == (2 if case in (review, replace) else 1)
                sent = "two requests for two revisions" if case in (review, replace) else "one request"
                print(f"PASS: {language}/{mode} choice {slot + 1}, exact undo in {elapsed * 1000:.1f} ms, "
                      f"{sent} and one GTK insertion")
            assert not readable(model) and not readable(marker)

        check_shared_choices(app, model, marker, configure, enter)

        # A previously chosen CJK draft followed by a reading exercises the
        # real editor boundary. No pasted text or direct state injection.
        for language, starter, head, tail, conversion, endings in [
            ("en", "", LONG_EN_SEED, "", "", LONG_EN_ENDINGS),
            ("zh-Hans", "weile", "为了防止大家用错版本，我们还在核对报告里最后两列的数据。"
             "在确认数字完全一致之前，请先不要把这份报告", "fagei", "发给",
             ["其他人，以免未核对完的数据被误用。", "需要使用这份报告的同事，以免大家引用了尚未确认的数据。"]),
            ("ja", "kakunin", "確認用の資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、"
             "このファイルを社外に", "kyouyuu", "共有", ["しないでください。", "することはお控えください。"]),
        ]:
            configure(language, "deep", "chat-completions-low")
            if starter:
                app.type_text(starter)
                app.wait(lambda: readable(model), "request for the initial conversion")
                model.choices = [head]
                model.handle_request()
                app.wait(lambda: qa.watch.latest.get("prediction") == "received", "initial draft")
                app.page(0)
                slot = next(i for i, row in enumerate(qa.watch.latest["candidates"][:6])
                            if row["text"] == head and row["source"] == "model")
                app.key(app.IBus.KEY_1 + slot, expect=head)
                app.type_text(tail)
            else:
                enter(head)
            seed, prefix = head + tail, head + conversion
            app.wait(lambda: app.seed_is(seed) and readable(model), "long draft request")
            app.page(0)
            local = qa.watch.latest["candidates"]
            assert local and all(row["source"] == "local" for row in local)
            model.endings = True
            obsolete = {"en": "reject this retired revision.", "zh-Hans": "已失效的测试收件人。",
                        "ja": "済みの古い結果です。"}[language]
            first_frame = retire_reply(seed, prefix, local, obsolete)
            model.choices = endings
            model.handle_request()
            assert model.inputs[-1] == model.inputs[-2]
            assert model.inputs[-1]["raw_composition"] == seed
            assert model.inputs[-1]["local_conversion"] == prefix
            app.wait(lambda: qa.watch.latest.get("prediction") == "received", "long draft choices")
            app.page(0)
            ranked = qa.watch.latest["candidates"]
            assert app.seed_is(seed) and ranked[0] == local[0]
            slots = [i for i, row in enumerate(ranked[:6])
                     if row["source"] == "model" and row["kind"] == "sentence"]
            assert len(slots) == 2
            for slot, ending in zip(slots, endings):
                row = ranked[slot]
                assert row["text"] == prefix + ending
                assert row["label"].startswith("…") and row["label"].endswith(ending + " · AI")
                assert row["ibus_label"].startswith("…") and ending[:6] in row["ibus_label"]
            app.key(app.IBus.KEY_1 + slots[0], expect=prefix + endings[0])
            app.expect_unchanged_buffer()
            app.key(app.IBus.KEY_BackSpace, expect=seed)
            app.page(0)
            app.stable(lambda: qa.watch.latest["candidates"] == ranked and not readable(model),
                       "undo lost long choices or resent the draft", .52)
            app.key(app.IBus.KEY_1 + slots[1], expect=prefix + endings[1])
            app.expect_unchanged_buffer()
            app.key(app.IBus.KEY_Return)
            app.finish(prefix + endings[1])
            assert len(model.inputs) == (3 if starter else 2)
            assert all(obsolete not in row["text"] for frame in qa.watch.frames[first_frame:]
                       for row in frame["candidates"]), "retired ending appeared on a native page"
            assert not readable(model) and not readable(marker)
            print(f"PASS: {language} long endings on cards {slots[0]+1}/{slots[1]+1}, "
                  "stale reply discarded, exact undo, alternate selection and a single full GTK insertion")
