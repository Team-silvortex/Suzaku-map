"""Exact source-only projection for the native core session split.

Historical guards retain their original hashes and physical assertions. The
partition guard checks the actual selectors and dispatch. Additive scenarios
must match their own fixture, call site and body before historical comparison.
It does not import or execute the native fixture.
"""
import hashlib
from pathlib import Path


IMPORT = "from fixtures.native_partition_projection import historical_source\n"
SELECTOR = '''def native_core_part(environment, only_flag):
    """A core subpart is valid only with the explicit core diagnostic mode."""
    if "SUZAKU_NATIVE_CORE_PART" not in environment:
        return None
    part = environment["SUZAKU_NATIVE_CORE_PART"]
    if only_flag != "SUZAKU_NATIVE_CORE_ONLY" or part not in ("lifecycle", "composition"):
        raise ValueError("Native core part requires CORE_ONLY and lifecycle or composition")
    return part


'''
PART_ASSIGN = "native_core_partition = native_core_part(os.environ, native_only_flag)\n"
LIFECYCLE = '''    check_native_presentation(bus, host_environment)
    check_tray_activation(bus)
    check_language_shortcut(bus)
    check_held_language_transitions(bus)
    check_custom_language_long_workflows(bus)
    check_post_process_preedit(bus)
    check_candidate_page_boundaries(bus)
    check_candidate_row_boundaries(bus)
    check_screen_keys(bus)
    check_english_prose_workflows(bus)
    check_japanese_daily_workflows(bus)
    check_engine_event_boundaries(bus)
    check_prediction_cancellation(bus)
    check_native_draft_limits(bus)
    check_prediction_length_boundaries(bus)
    check_commit_target_boundaries(bus)
    check_cancel_target_boundaries(bus)
    check_draft_end_prediction_boundaries(bus)
    check_language_target_boundaries(bus)
    check_content_type_commit_boundaries(bus)
    check_content_type_prediction_boundaries(bus)
    check_engine_destruction(bus)
    check_engine_destruction_prediction(bus)
    check_committed_model_context(bus)
'''
LIFECYCLE_ROUTED = ('    if native_core_partition != "composition":\n'
                    + "".join("    " + line for line in LIFECYCLE.splitlines(keepends=True))
                    + '    if native_core_partition == "lifecycle":\n'
                      '        raise SystemExit(0)\n')
RECOVERY = '    check_password_probe_cleanup(bus)\n    check_engine_recovery(bus)\n'
RECOVERY_ROUTED = ('    if native_core_partition != "composition":\n'
                   '        check_password_probe_cleanup(bus)\n'
                   '        check_engine_recovery(bus)\n')
SHELL_VALIDATION = '''  if [[ ${SUZAKU_NATIVE_CORE_PART+x} == x ]]; then
    if [[ $suzaku_ci_selected_flag != SUZAKU_NATIVE_CORE_ONLY ||
          ( $SUZAKU_NATIVE_CORE_PART != lifecycle && $SUZAKU_NATIVE_CORE_PART != composition ) ]]; then
      printf 'Native core part requires CORE_ONLY and lifecycle or composition\\n' >&2
      return 2
    fi
  fi
'''
CORE_CASE = '      core) suzaku_ci_partition_env=(SUZAKU_NATIVE_CORE_ONLY=1) ;;\n'
CORE_CASES = '''      core-lifecycle) suzaku_ci_partition_env=(SUZAKU_NATIVE_CORE_ONLY=1 SUZAKU_NATIVE_CORE_PART=lifecycle) ;;
      core-composition) suzaku_ci_partition_env=(SUZAKU_NATIVE_CORE_ONLY=1 SUZAKU_NATIVE_CORE_PART=composition) ;;
      recovery) suzaku_ci_partition_env=(SUZAKU_NATIVE_RECOVERY_ONLY=1) ;;
'''
GUARDS = {
    "test-native-model-fixture.py", "test-held-language-coverage.py",
    "test-custom-language-coverage.py", "test-custom-boundary-coverage.py",
    "test-custom-continuation-coverage.py", "test-custom-long-coverage.py",
}
MODEL_DISPATCH_GUARD = '''    def test_core_session_dispatch_guard(self):
        result = subprocess.run(["/usr/bin/python3", "-B", str(Path(__file__).with_name(
            "test-native-core-partitions.py"))], capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

'''
UI_GATE_ANCHOR = "    settings_native_test::native_tone_controls_follow_acknowledgements_and_reload \\\n"
UI_GATE_SUCCESSOR = "    functional_network_audit_test::audit_provider_change_must_forget_standalone_commit_context \\\n"
ADDED_UI_GATES = (
    "    settings_native_test::native_input_errors_are_visible_in_settings_and_compact_panel \\\n"
    "    report_native_test::native_report_details_are_read_only_and_require_presented_gestures \\\n"
)
PRESENTED_UI_GATE_ANCHOR = "    candidates_native_test::native_candidate_clicks_and_async_refresh_are_safe \\\n"
PRESENTED_UI_GATE_SUCCESSOR = "    settings_native_test::native_tone_controls_follow_acknowledgements_and_reload \\\n"
PRESENTED_UI_GATES = (
    "    candidate_keyboard_native_test::numbered_choices_wait_for_the_presented_candidate_identity \\\n"
    "    candidate_keyboard_native_test::keyboard_enter_honors_explicit_selection_and_acknowledgements \\\n"
    "    prediction_feedback_native_test::native_prediction_feedback_is_render_local_and_preserves_draft_and_delivery_feedback \\\n"
)
CANDIDATE_ENV_BEFORE = '    if [[ "$suzaku_ci_test" == candidates_native_test::* ]]; then\n'
CANDIDATE_ENV_AFTER = (
    '    if [[ "$suzaku_ci_test" == candidates_native_test::* ||\n'
    '          "$suzaku_ci_test" == candidate_keyboard_native_test::* ]]; then\n'
)
ASSISTANT_UI_GATE_NAME = "assistant_native_test::native_assistant_isolated_composer_and_single_use_proposals"
ASSISTANT_UI_GATE = f"    {ASSISTANT_UI_GATE_NAME} \\\n"
ASSISTANT_UI_GATE_ANCHOR = "    report_native_test::native_report_details_are_read_only_and_require_presented_gestures \\\n"
ASSISTANT_COMPLETION_UI_GATE_NAME = "assistant_completion_native_test::native_assistant_completion_reconciles_candidate_busy_without_newer_frames"
ASSISTANT_COMPLETION_UI_GATE = f"    {ASSISTANT_COMPLETION_UI_GATE_NAME} \\\n"


def replace_once(source, before, after):
    if source.count(before) != 1:
        raise AssertionError("Native partition projection requires one exact routing block")
    return source.replace(before, after, 1)


def project_adoption_restore(source):
    """Require the keyboard and owned undo checks on top of all original assertions."""
    source = replace_once(source, '                completed = watch.latest["candidates"]\n', '')
    source = replace_once(source,
                          '            assert len(matching) == 1, (language, route, "restored prefix was sent twice")\n',
                          '')
    begin = '                restored = watch.latest\n'
    if source.count(begin) != 1:
        raise AssertionError("Expected one restored continuation observation")
    first = source.index(begin)
    end = source.find('        assert context.process_key_event(IBus.KEY_Return, 0, 0)\n', first)
    block = source[first:end]
    if end < first or hashlib.sha256(block.encode()).hexdigest() != "d2f24752c423a5a517ca5572587cb35109e193ebba3b60cbdbec3b766b62d9e7":
        raise AssertionError("Deep continuation undo and request count checks changed")
    return replace_once(source, block, "")


def project_prediction_notices(source):
    """Verify each display assertion at its call site before comparing older fixtures."""
    additions = (
        ('                self.frames.append(frame)\n',
         '''                if not frame["seed"]:
                    assert "prediction" not in frame, "a hidden draft leaked model activity"
'''),
        ('                    assert watch.latest["seed"] == seed and watch.latest["candidates"] == local\n'
         '                    if failure == "http-503":\n',
         '''                    wait(lambda: watch.latest.get("prediction") == "pending",
                         "the host advertises prediction without blocking local input")
                    pending_frame = watch.latest
'''),
        ('                    wait(gate["finished"].is_set, "failed HTTP fixture completed")\n',
         '''                    status = "timeout" if failure == "timeout" else "unavailable"
                    wait(lambda: watch.latest.get("prediction") == status,
                         "unchanged candidates still retire the pending notice")
                    assert watch.latest == dict(pending_frame, prediction=status), (
                        "a status-only change must preserve the candidate revision and payload")
'''),
        ('        config.write_text(json.dumps(dict(saved, llm_completion_mode="deep")))\n',
         '        first_frame = len(watch.frames)\n'),
        ('                assert len(model_requests) == start + 1\n',
         '''                assert any(f.get("prediction") == "deep_pending" and f["seed"] == seed
                           and f["candidates"] == local for f in watch.frames[first_frame:])
                assert watch.latest.get("prediction") == "received"
'''),
    )
    for anchor, addition in additions:
        source = replace_once(source, addition + anchor, anchor)
    return source


def project_sentence_continuation(source):
    """Require the extra case at its original call site, then recover the prior suite."""
    before = '            candidates = [{"text": "hello sunshine today.", "kind": "sentence"}]\n'
    fixture = (
        '        if composition == "preview only ":\n'
        '            candidates = ["replace the whole document.", "preview only the changes in this project and wait for confirmation."]\n'
    )
    after = '        if composition.startswith("note ") and composition.endswith("hel"):\n'
    source = replace_once(source, before + fixture + after, before + after)
    before = "    check_sentence_only_prediction(other, watch, other_commits, other_lookup)\n"
    call = "    check_sentence_continuation(other, watch, other_commits, other_lookup)\n"
    after = "    check_model_literal_prefixes(other, watch, other_commits, other_lookup)\n"
    source = replace_once(source, before + call + after, before + after)
    start = "def check_sentence_continuation(context, watch, commits, lookup):\n"
    end = "def check_model_literal_prefixes(context, watch, commits, lookup):\n"
    if source.count(start) != 1 or source.count(end) != 1:
        raise AssertionError("Expected one deep sentence case and one literal prefix case")
    block = source[source.index(start):source.index(end)]
    if hashlib.sha256(block.encode()).hexdigest() != "34215ac01368c1816f5f4c796487b20c5b61d74ffd979588e45646a311a383d3":
        raise AssertionError("Deep sentence adoption workflow changed")
    return replace_once(source, block, "")


def project_reviewed_language(source):
    """Require the exact keep-draft scenario in the composition partition."""
    before = "    check_whitespace_commit(context, watch, commits)\n"
    call = "    check_reviewed_language(context, watch, commits)\n"
    after = "    check_settings_file_boundaries(context, watch, commits)\n"
    source = replace_once(source, before + call + after, before + after)
    start = "def check_reviewed_language(context, watch, commits):\n"
    end = "def check_settings_file_boundaries(context, watch, commits):\n"
    if source.count(start) != 1 or source.count(end) != 1:
        raise AssertionError("Expected one reviewed language case and one settings file case")
    block = source[source.index(start):source.index(end)]
    if hashlib.sha256(block.encode()).hexdigest() != "d62b39e67197269890d9cdc7d3cb9843ad1ef3a1cfec84a600faa44d39181b1d":
        raise AssertionError("Reviewed language workflow changed")
    return replace_once(source, block, "")


def project_settings_drain(source):
    """Check the stronger worker barriers before comparing the original language cases."""
    # Reconstruct only the four old /proc readers. The hashes still pin
    # each captured host, worker count, wait predicate and timeout.
    binding = '    workers = functools.partial(settings_worker_count, host)\n'
    readers = (
        ("name", "  # A worker can exit while its owned /proc entry is read."),
        ("entry", "  # A task can finish while its owned /proc entry is read."),
        ("entry", ""),
        ("entry", ""),
    )
    if source.count(binding) != len(readers):
        raise AssertionError("All four settings probes must use the shared worker counter")
    for entry, comment in readers:
        prior = (
            '\n    def workers():\n'
            '        count = 0\n'
            f'        for {entry} in Path(f"/proc/{{host.pid}}/task").glob("*/comm"):\n'
            '            try:\n'
            f'                count += {entry}.read_text().strip() == "suzaku-settings"\n'
            '            except FileNotFoundError:\n'
            f'                pass{comment}\n'
            '        return count\n'
        )
        source = source.replace(binding, prior, 1)
    source = replace_once(source, '    settings_drained, settings_worker_count,\n', '')
    source = replace_once(source,
                          '            result = json.loads(command("Len"))\n'
                          '            assert result["ok"], (case, result["error"])\n',
                          '            assert json.loads(command("Len"))["ok"]\n')
    for indent, label in (
        (16, "slow keyboard setting entered durable-write barrier"),
        (20, "pending switch reached controlled durable-write barrier"),
        (20, "held switch reached controlled durable-write barrier"),
    ):
        anchor = f'wait(entered.exists, "{label}")\n'
        check = 'assert settings_worker_count(active_host()) == 1, "expected one blocked settings worker"\n'
        source = replace_once(source, anchor + ' ' * indent + check, anchor)
    # Only these five waits lacked worker evidence. The frozen bytes below
    # still constrain their exact positions, labels, deadlines and assertions.
    required = 'wait(lambda: settings_drained(active_host(), finished),'
    prior = 'wait(lambda: finished.exists() and not list(runtime.glob(".suzaku-*.tmp")),'
    if source.count(required) != 5 or prior in source:
        raise AssertionError("All five language waits must observe the settings worker exit")
    return source.replace(required, prior)


def project_lookup_callbacks(source):
    """Preserve the original presentation workflow and require its new late-event checks."""
    start = "    check_lookup_callbacks(bus)\n"
    end = "\n\ndef check_cursor_geometry(context, watch, commits):\n"
    if source.count(start) != 1 or source.count(end) != 1:
        raise AssertionError("Expected one lookup callback scenario after the presentation checks")
    block = source[source.index(start):source.index(end)]
    if hashlib.sha256(block.encode()).hexdigest() != "f92d531a95b6410c99b300d85e608951d6f32c859fccc6bb10eab5b322a4f9ad":
        raise AssertionError("Lookup callback workflow changed")
    return replace_once(source, block, "")


def project_native(source):
    if "native_core_partition" not in source:
        return source
    source = project_lookup_callbacks(source)
    source = project_settings_drain(source)
    source = project_adoption_restore(source)
    source = project_prediction_notices(source)
    source = project_reviewed_language(source)
    source = project_sentence_continuation(source)
    source = replace_once(source, SELECTOR, "")
    source = replace_once(source, PART_ASSIGN, "")
    source = replace_once(source, LIFECYCLE_ROUTED, LIFECYCLE)
    return replace_once(source, RECOVERY_ROUTED, RECOVERY)


def project_assistant_ui_gate(source):
    """Reverse exactly one required assistant gate between its original neighbours."""
    if source.count(ASSISTANT_UI_GATE_NAME) != 1:
        raise AssertionError("Native partition projection requires one exact assistant UI gate")
    return replace_once(
        source, ASSISTANT_UI_GATE_ANCHOR + ASSISTANT_UI_GATE + UI_GATE_SUCCESSOR,
        ASSISTANT_UI_GATE_ANCHOR + UI_GATE_SUCCESSOR)


def project_runner(source):
    # Actual runners must retain both required assistant gates. Historical
    # synthetic inputs use explicit prior projections, never a missing fallback.
    return project_prior_assistant_runner(project_assistant_completion_ui_gate(source))


def project_assistant_completion_ui_gate(source):
    """Remove only the required completion gate after the original assistant gate."""
    if source.count(ASSISTANT_COMPLETION_UI_GATE_NAME) != 1:
        raise AssertionError("Native partition projection requires one exact assistant completion UI gate")
    return replace_once(
        source, ASSISTANT_UI_GATE + ASSISTANT_COMPLETION_UI_GATE + UI_GATE_SUCCESSOR,
        ASSISTANT_UI_GATE + UI_GATE_SUCCESSOR)


def project_prior_assistant_runner(source):
    # Preserve the previous assistant-gate projection as an explicit historical
    # input path. Production/historical_source always enters project_runner.
    return project_historical_runner(project_assistant_ui_gate(source))


def project_historical_runner(source):
    # The three presented-candidate/feedback gates and their one environment
    # extension are one exact additive change. No arbitrary name filtering or
    # environment/body changes can disappear into the historical fingerprint.
    if (any(line.strip() in source for line in PRESENTED_UI_GATES.splitlines())
            or CANDIDATE_ENV_AFTER in source):
        source = replace_once(
            source, PRESENTED_UI_GATE_ANCHOR + PRESENTED_UI_GATES + PRESENTED_UI_GATE_SUCCESSOR,
            PRESENTED_UI_GATE_ANCHOR + PRESENTED_UI_GATE_SUCCESSOR)
        source = replace_once(source, CANDIDATE_ENV_AFTER, CANDIDATE_ENV_BEFORE)
    # Reverse only the two exact additive UI entries, in their original order
    # and between unchanged neighbours. Never erase a changed check or timeout.
    if any(line.strip() in source for line in ADDED_UI_GATES.splitlines()):
        source = replace_once(source, UI_GATE_ANCHOR + ADDED_UI_GATES + UI_GATE_SUCCESSOR,
                              UI_GATE_ANCHOR + UI_GATE_SUCCESSOR)
    if "core-lifecycle" not in source:
        return source
    source = replace_once(source,
                          "  suzaku_ci_native_partitions=(core-lifecycle core-composition recovery fallback)\n",
                          "  suzaku_ci_native_partitions=(core fallback)\n")
    source = replace_once(source, SHELL_VALIDATION, "")
    source = replace_once(source, CORE_CASES, CORE_CASE)
    source = replace_once(source,
                          "  if [[ ${suzaku_ci_native_partitions[*]} == 'core-lifecycle core-composition recovery fallback' ]]; then\n",
                          "  if [[ ${suzaku_ci_native_partitions[*]} == 'core fallback' ]]; then\n")
    return replace_once(source,
                        "  # Full gates build once and retain every assertion across four fresh sessions.\n",
                        "  # Full gates build once and retain every assertion across two fresh sessions.\n")


def project_guard(source, name):
    if name not in GUARDS:
        raise AssertionError("Unknown historical native partition guard")
    if IMPORT not in source:
        return source
    source = replace_once(source, IMPORT, "")
    if name == "test-native-model-fixture.py":
        source = replace_once(source, MODEL_DISPATCH_GUARD, "")
    if name == "test-held-language-coverage.py":
        bridge_read = 'historical_source(ROOT / "src/linux/ibus_engine_bridge.c")'
        if source.count(bridge_read) != 2:
            raise AssertionError("Held-language projection requires two exact bridge reads")
        source = source.replace(bridge_read, '(ROOT / "src/linux/ibus_engine_bridge.c").read_text()')
    # These substitutions reverse source reads only. Existing hash assertions,
    # mutation tests, AST projections and physical workflow bodies stay intact.
    for before, after in (
        ("historical_source(NATIVE_PATH)", "NATIVE_PATH.read_text()"),
        ("historical_source(cls.source)", "cls.source.read_text()"),
        ('historical_source(Path(__file__).with_name("test-linux-ci.sh"))',
         'Path(__file__).with_name("test-linux-ci.sh").read_text()'),
        ("historical_source(ROOT / path).encode()", "(ROOT / path).read_bytes()"),
        ("historical_source(ROOT / name).encode()", "(ROOT / name).read_bytes()"),
        ('historical_source(ROOT / "scripts/test-linux-ci.sh").encode()',
         '(ROOT / "scripts/test-linux-ci.sh").read_bytes()'),
        ("historical_source(ROOT / path)", "(ROOT / path).read_text()"),
        ('historical_source(ROOT / "scripts/test-held-language-coverage.py")',
         '(ROOT / "scripts/test-held-language-coverage.py").read_text()'),
    ):
        source = source.replace(before, after)
    if "historical_source(" in source:
        raise AssertionError("Unexpected historical source routing")
    return source


def historical_source(path):
    path = Path(path)
    source = path.read_text()
    if path.name == "ibus_engine_bridge.c":
        from fixtures.native_owned_edit_projection import historical_bridge
        return historical_bridge(path, source)
    if path.name == "test-native-sync.py":
        return project_native(source)
    if path.name == "test-linux-ci.sh":
        return project_runner(source)
    if path.name in GUARDS:
        return project_guard(source, path.name)
    return source
