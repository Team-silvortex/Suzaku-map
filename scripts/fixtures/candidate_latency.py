"""Measure synthetic XTest injection through the first settled panel present.

Run via test-linux-apps.sh latency. Set SUZAKU_CANDIDATE_QA_BURST=1 for
five-key sequences. Only the private GTK fixture creates events.
All clocks use Linux CLOCK_MONOTONIC. Observer polling is outside the interval.
"""

import json
import time


def _events(stream):
    """Read complete records once, preserving a partial concurrent write."""
    while True:
        offset = stream.tell()
        line = stream.readline()
        if not line.endswith(b"\n"):
            if line:
                stream.seek(offset)
            return
        if line.startswith(b"Suzaku latency: "):
            event = json.loads(line.removeprefix(b"Suzaku latency: "))
            yield event["stage"], event
        elif line.startswith(b"Suzaku frame: "):
            yield "frame", json.loads(line.removeprefix(b"Suzaku frame: "))


def _durations(start, stamps):
    # The engine reports both its end and elapsed time. A later resize may
    # require several frames, so queue includes any earlier transitional draws.
    points = [start, stamps["engine"] - stamps["elapsed_ns"], stamps["engine"],
              stamps["published"], stamps["received"], stamps["render"], stamps["present"]]
    assert 0 < start and points == sorted(points) and points[-1] <= time.monotonic_ns(), (
        "out-of-order latency timestamps", points)
    names = ("dispatch", "engine", "publish", "delivery", "queue", "render")
    result = {name: end - begin for name, begin, end in zip(names, points, points[1:])}
    return dict(result, total=points[-1] - start)


def _measure(app, host_log, panel_log, symbol, seed, *, leading=()):
    qa = app.qa
    before = qa.watch.latest
    sequence_start = time.monotonic_ns()
    expected_engines = 1 + sum(bool(text) for _, text in leading)
    if leading:
        # Only the last key waits for a host snapshot. The private observer
        # sees every edit even when the panel coalesces intermediate pages.
        qa.watch.frames.clear()
        for key, _ in leading:
            app.key(key, burst=True)
    start = app.key(symbol, expect=seed, burst=bool(leading))
    target = qa.watch.latest
    if leading:
        expected = [text for _, text in leading] + [seed]
        seen = {}
        for frame in qa.watch.frames:
            assert frame["host"] == before["host"] and frame["context"] == before["context"]
            assert frame["focused"] and not frame["private"] and frame["language"] == before["language"]
            if frame["revision"] > before["revision"]:
                assert seen.setdefault(frame["revision"], frame["seed"]) == frame["seed"]
        assert list(seen.values()) == expected, "lost, duplicated or reordered edits"
    assert target["revision"] > before["revision"]
    assert target["host"] == before["host"] and target["context"] == before["context"]
    assert target["language"] == before["language"] and target["candidates"]
    assert target.get("cursor") is not None, "missing the follow-caret anchor"
    assert all(row["source"] == "local" for row in target["candidates"])
    stamps = {}
    transitional = 0
    engines = 0
    last_presented = 0

    def settled():
        nonlocal transitional, engines, last_presented
        host = qa.watch.latest
        assert app.seed_is(seed) and host["host"] == target["host"]
        assert host["context"] == target["context"] and host["revision"] == target["revision"]
        assert app.companion.poll() is None
        for stream in (host_log, panel_log):
            for stage, event in _events(stream):
                if stage == "frame":
                    if event.get("native_page") and event["native_context"] == target["context"]:
                        assert last_presented <= event["native_revision"] <= target["revision"]
                        last_presented = event["native_revision"]
                    if event.get("window") == "Main" and app.page_ready(frame=event):
                        assert "present" in stamps and "render" in stamps, "missing frame timestamps"
                        assert event["layout_mode"] == "follow-caret" and not event["input_expanded"]
                        app.check_page(event)
                        return True
                    # A second frame may settle the same revision after a resize.
                    # Its timestamps must belong to that draw, too.
                    if "present" in stamps and event.get("viewport_settled") is False:
                        transitional += 1
                    stamps.pop("render", None)
                    stamps.pop("present", None)
                    continue
                if event["ns"] < sequence_start:
                    continue
                if stage == "engine":
                    engines += 1
                    if engines == expected_engines:
                        stamps["elapsed_ns"] = event["elapsed_ns"]
                        stamps[stage] = event["ns"]
                elif (event["ns"] >= start and event["revision"] == target["revision"] and
                      event["context"] == target["context"]):
                    if stage in ("render", "present"):
                        stamps[stage] = event["ns"]
                    else:
                        stamps.setdefault(stage, event["ns"])
        return False

    app.wait(settled, "missing a settled candidate frame for the current edit")
    assert engines == expected_engines, "unexpected number of engine updates"
    assert not app.insertions, "an edit unexpectedly reached the GTK document"
    return _durations(start, stamps), transitional


def _summary(samples):
    assert len(samples) >= 100, "p99 requires at least 100 distinct edits"
    # Nearest rank. Each stage has its own distribution.
    columns = {name: sorted(row[name] for row in samples) for name in samples[0]}
    return {f"p{p}": {name: values[(p * len(values) - 1) // 100] for name, values in columns.items()}
            for p in (50, 95, 99)}


def _bursts(app, host_log, panel_log, language, cycle):
    assert len(cycle) == 10
    groups = {"typing": cycle[:5], "backspace": cycle[5:]}
    samples = {direction: [] for direction in groups}
    for turn in range(101):
        for direction, changes in groups.items():
            row, _ = _measure(app, host_log, panel_log, *changes[-1], leading=changes[:-1])
            if turn:
                samples[direction].append(row)
    for direction, rows in samples.items():
        print("BURST " + json.dumps(dict(language=language, direction=direction,
                                         samples=len(rows), keys=5, units="ns", **_summary(rows))),
              flush=True)
    # Delete through empty, then immediately retype the same prefix. An old
    # page matching only the spelling must never satisfy the revision check.
    prefix = cycle[-1][1]
    assert app.seed_is(prefix)
    erase = (app.IBus.KEY_BackSpace, "")
    _measure(app, host_log, panel_log, *cycle[1],
             leading=[cycle[0], cycle[-1], erase, (ord(prefix), prefix), cycle[0]])
    for key, _ in cycle[-2:]:
        app.key(key, burst=True)
    app.key(erase[0], expect="", burst=True)
    app.stable(lambda: app.seed_is("") and not app.qa.watch.latest["candidates"],
               "deleted candidates came back")
    if app.panel_window_mapped("Main"):
        # A manually opened window keeps its page descriptor even at zero
        # rows. Check the actual presented revision, text, cards and controls.
        latest = [event for stage, event in _events(panel_log)
                  if stage == "frame" and event.get("window") == "Main"]
        assert latest and app.page_ready(frame=latest[-1])
        app.check_page(latest[-1])
        assert not any(t["kind"].startswith(("Candidate(", "NativeCandidatePage("))
                       for t in latest[-1]["controls"])
    assert not app.insertions


def run(app):
    qa = app.qa
    assert qa.os.environ["SUZAKU_APP_QA_SUITE"] == "latency"
    assert json.loads(qa.command("S"))["settings"]["llm_enabled"] is False
    burst = qa.os.environ.get("SUZAKU_CANDIDATE_QA_BURST") == "1"
    host, = [p for p in qa.processes if p.args == [str(qa.bins / "linux_ime_host")]]

    def log(process):
        return (qa.root / f"process-{qa.processes.index(process)}.log").open("rb")

    with log(host) as host_log, log(app.companion) as panel_log:
        for language, word in (("en", "please"), ("zh-Hans", "xiexie"), ("ja", "kansha")):
            app.language(language)
            first, first_transitions = _measure(app, host_log, panel_log, ord(word[0]), word[0])
            # Five forward edits and five deletions, keeping the first
            # character and the candidate panel active between cycles.
            cycle = [(ord(word[i]), word[:i + 1]) for i in range(1, len(word))]
            cycle += [(app.IBus.KEY_BackSpace, word[:i]) for i in range(len(word) - 1, 0, -1)]
            if burst:
                _bursts(app, host_log, panel_log, language, cycle)
                continue
            samples = []
            transitions = 0
            for turn in range(11):
                for symbol, seed in cycle:
                    row, extra = _measure(app, host_log, panel_log, symbol, seed)
                    if turn:  # Discard one full warmup pass.
                        samples.append(row)
                        transitions += extra
            app.cancel()
            assert len(samples) == 100
            summary = dict(language=language, samples=len(samples), units="ns",
                           transitional_frames=transitions, first_transitions=first_transitions,
                           first=first, **_summary(samples))
            print("LATENCY " + json.dumps(summary), flush=True)
            if qa.os.environ.get("SUZAKU_APP_QA_KEEP") == "1":
                (qa.root / f"latency-{language}.json").write_text(json.dumps(samples))
    count = "600 matched five-key bursts" if burst else "300 matched local edits"
    print(f"PASS: {count} on private GTK3/IBus through panel present", flush=True)
