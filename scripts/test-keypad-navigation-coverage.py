#!/usr/bin/env python3
"""Lightweight guards for appended keypad navigation; no native/UI execution.

NumLock-off navigation is a new bounded compatibility feature. These source
checks do not constitute real keyboard, installation or complete-gate evidence.
"""
import ast
import copy
import hashlib
from pathlib import Path
import re
import unittest
from fixtures.native_owned_edit_projection import (
    COMPANION_ADDITION, OWNED_DISPATCH, checked_projection, project_bridge,
)


ROOT = Path(__file__).resolve().parent.parent
NATIVE_PATH = ROOT / "scripts/test-native-sync.py"
KEYBOARD_PATH = ROOT / "scripts/test-linux-keyboard.py"
NATIVE_SOURCE = NATIVE_PATH.read_text()
KEYBOARD_SOURCE = KEYBOARD_PATH.read_text()
NATIVE = ast.parse(NATIVE_SOURCE)
KEYBOARD = ast.parse(KEYBOARD_SOURCE)
BRIDGE = (ROOT / "src/linux/ibus_engine_bridge.c").read_text()

# Independently captured before the two new helpers/calls or C aliases existed.
ROW_BOUNDARY_HASH = "e39198fcdeb5fcfa596374ee083e6dda915498ebb9f9aa7bae9e49a8790af175"
KEYBOARD_TRY_HASH = "691933ec8840089a5f5d1ff36d83a27439ebc7f4395c97a09a7b338cbc644748"
KEYBOARD_CLASS_HASH = "39abb116a04783fc0d28660cb611266196eacef2a2f1fd89ba650c06060dcfa9"
KEYBOARD_BEFORE_HASH = "18752912fbff9f87ed4c11a09ac058de41cbf4b185d764150f38327e25fe5326"
UNCHANGED_NATIVE_HASHES = {
    "check_mixed_keyboard": "f53e875b7759cf654677561eb13b909641ad1724b8c5d9feb8c74f0ca7b775ef",
    "check_adoption_key_repeats": "ffe989bbd620813a141697706378ef8a9338b48cf3d25ab6107a975c120eee2d",  # gitleaks:allow -- fixed regression AST SHA-256, not a credential
    "check_candidate_page_boundaries": "f36be9314cb915b50a1a9d06820ed9a7ca18a586d735760e718deaf1608f1646",
    "type_seed": "8ccb8135d0048a9b59ab7f27f9937f7a786bd72043f704eaca00d68a264bcd82",
    "select_keyboard_candidate": "c2878c1f100e655ff2a64f673325428ac74d230f30267c2bf1ffcebf0fd8a948",
    "EnginePeer": "151b908eb61809773a5a4914e19066eca71fa16c8896bb85203a7abb30f6defc",
}
DIGIT_REGION_HASH = "03b6ab2968d7973f99151c3cc0b0eab1e396267ff1eb0badbf20f3b14ba21043"
DIGIT_WITH_LITERAL_UNDO_HASH = "7ab454b2272bb4c06e39951728f96f53b7bffa5cbf66edf151652e052e7f08b1"
BRIDGE_BEFORE_HASH = "04a6651dd86b7af615b352515df3052d23900dbc522aa9199a7d2f6436e63787"
KEYVALS = ["KP_Up", "KP_Down", "KP_Left", "KP_Right", "KP_Prior", "KP_Next"]
NATIVE_CASES = """[
    ("KP_Up", IBus.KEY_KP_Up, "row", False),
    ("KP_Down", IBus.KEY_KP_Down, "row", True),
    ("KP_Left", IBus.KEY_KP_Left, "row", False),
    ("KP_Right", IBus.KEY_KP_Right, "row", True),
    ("KP_Prior", IBus.KEY_KP_Prior, "page", False),
    ("KP_Next", IBus.KEY_KP_Next, "page", True),
]"""
LANGUAGES = [("en", "hel", "hello"), ("zh-Hans", "nihao", "你好")]
C_ALIAS_ADDITIONS = [
    ("    /* NumLock-off keypad navigation is the same gesture, not a literal digit.\n"
     "     * Keep raw keysyms through Compose above; do not remap physical keycodes. */\n", ""),
    ("if (keyval == IBUS_KEY_Page_Up || keyval == IBUS_KEY_Page_Down ||\n"
     "        keyval == IBUS_KEY_KP_Prior || keyval == IBUS_KEY_KP_Next)",
     "if (keyval == IBUS_KEY_Page_Up || keyval == IBUS_KEY_Page_Down)"),
    ("suzaku_ibus_engine_change_page(self,\n"
     "            keyval == IBUS_KEY_Page_Down || keyval == IBUS_KEY_KP_Next);",
     "suzaku_ibus_engine_change_page(self, keyval == IBUS_KEY_Page_Down);"),
    ("if (keyval == IBUS_KEY_Up || keyval == IBUS_KEY_Left ||\n"
     "        keyval == IBUS_KEY_KP_Up || keyval == IBUS_KEY_KP_Left)",
     "if (keyval == IBUS_KEY_Up || keyval == IBUS_KEY_Left)"),
    ("if (keyval == IBUS_KEY_Down || keyval == IBUS_KEY_Right || keyval == IBUS_KEY_Tab ||\n"
     "        keyval == IBUS_KEY_KP_Down || keyval == IBUS_KEY_KP_Right)",
     "if (keyval == IBUS_KEY_Down || keyval == IBUS_KEY_Right || keyval == IBUS_KEY_Tab)"),
]


def digest(node):
    return hashlib.sha256(ast.dump(node, include_attributes=False).encode()).hexdigest()


def same_ast(left, right):
    return ast.dump(left, include_attributes=False) == ast.dump(right, include_attributes=False)


def statement(text):
    return ast.parse(text).body[0]


def only(nodes, label):
    nodes = list(nodes)
    if len(nodes) != 1:
        raise AssertionError(f"Expected exactly one {label}, found {len(nodes)}")
    return nodes[0]


def definition(tree, name):
    return only((node for node in tree.body
                 if isinstance(node, (ast.FunctionDef, ast.ClassDef)) and node.name == name), name)


def outer_try(node):
    return only((item for item in node.body if isinstance(item, ast.Try)), "outer try")


def direct_loop(body, target):
    expected = statement(target + " = None").targets[0]
    return only((item for item in body if isinstance(item, ast.For)
                 and same_ast(item.target, expected)), f"loop over {target}")


def top_value(node, name):
    item = only((item for item in node.body if isinstance(item, ast.Assign)
                 and len(item.targets) == 1 and isinstance(item.targets[0], ast.Name)
                 and item.targets[0].id == name), f"assignment {name}")
    return item.value


def exact_call(node, name, bus=False):
    return (isinstance(node, ast.Expr) and isinstance(node.value, ast.Call)
            and isinstance(node.value.func, ast.Name) and node.value.func.id == name
            and not node.value.keywords
            and ((len(node.value.args) == 1 and isinstance(node.value.args[0], ast.Name)
                  and node.value.args[0].id == "bus") if bus else not node.value.args))


def project_tail_call(node, name, bus=False):
    projected = copy.deepcopy(node)
    owner = outer_try(projected) if isinstance(projected, ast.FunctionDef) else projected
    if owner.body and exact_call(owner.body[-1], name, bus):
        owner.body.pop()
    return projected


# Keep the original keypad baseline independent of the frame reader.
# Only the exact new call may stand in for the old nested read loop.
GTK_FRAME_READ = """        for _, value in qa.panel_log_frames(index):
            if value.get("window") == kind:
                return value
"""
GTK_FRAME_READ_BEFORE = """        lines = (qa.root / f"process-{index}.log").read_text().splitlines()
        for line in reversed(lines):
            if line.startswith("Suzaku frame: "):
                try:
                    value = qa.json.loads(line.removeprefix("Suzaku frame: "))
                except qa.json.JSONDecodeError:
                    continue
                if value.get("window") == kind:
                    return value
"""


def restore_frame_reader(source):
    if source.count(GTK_FRAME_READ) != 1:
        raise AssertionError("Expected one exact shared panel frame reader")
    return source.replace(GTK_FRAME_READ, GTK_FRAME_READ_BEFORE)


def c_process_body(source):
    match = re.search(r"\bsuzaku_ibus_engine_process_key_event\s*\([^;{}]*\)\s*\{", source)
    if match is None:
        raise AssertionError("Missing native key-event function")
    start, depth = match.end(), 1
    for index in range(start, len(source)):
        depth += (source[index] == "{") - (source[index] == "}")
        if depth == 0:
            return source[start:index]
    raise AssertionError("Unterminated native key-event function")


def brace_end(source, start):
    depth = 1
    for index in range(start + 1, len(source)):
        depth += (source[index] == "{") - (source[index] == "}")
        if depth == 0:
            return index
    raise AssertionError("Unterminated C block")


class KeypadNavigationCoverageTests(unittest.TestCase):
    def assert_has_statement(self, node, text):
        expected = statement(text)
        self.assertTrue(any(same_ast(item, expected) for item in ast.walk(node)), text)

    def test_sources_compile_without_importing_native_or_physical_suites(self):
        compile(NATIVE, str(NATIVE_PATH), "exec")
        compile(KEYBOARD, str(KEYBOARD_PATH), "exec")

    def test_old_row_boundary_matrix_only_gets_one_exact_tail_call(self):
        node = definition(NATIVE, "check_candidate_row_boundaries")
        self.assertEqual(digest(project_tail_call(node, "check_keypad_navigation", bus=True)),
                         ROW_BOUNDARY_HASH)
        self.assertTrue(exact_call(outer_try(node).body[-1], "check_keypad_navigation", bus=True))
        calls = [call for call in ast.walk(node) if isinstance(call, ast.Call)
                 and isinstance(call.func, ast.Name) and call.func.id == "check_keypad_navigation"]
        self.assertEqual(len(calls), 1)

    def test_old_49_and_custom_7_keyboard_matrices_only_get_one_exact_tail_call(self):
        owner = outer_try(KEYBOARD)
        self.assertEqual(digest(project_tail_call(owner, "run_keypad_navigation")), KEYBOARD_TRY_HASH)
        self.assertTrue(exact_call(owner.body[-1], "run_keypad_navigation"))
        self.assertEqual(digest(definition(KEYBOARD, "Keyboard")), KEYBOARD_CLASS_HASH)
        calls = [call for call in ast.walk(owner) if isinstance(call, ast.Call)
                 and isinstance(call.func, ast.Name) and call.func.id == "run_keypad_navigation"]
        self.assertEqual(len(calls), 1)

    def test_whole_gtk_source_only_changes_the_reader_helper_and_exact_tail_call(self):
        helper = definition(KEYBOARD, "run_keypad_navigation")
        self.assertFalse(helper.decorator_list)
        call = outer_try(KEYBOARD).body[-1]
        self.assertTrue(exact_call(call, "run_keypad_navigation"))
        lines = KEYBOARD_SOURCE.splitlines(keepends=True)
        self.assertEqual(lines[helper.end_lineno:helper.end_lineno + 2], ["\n", "\n"])
        self.assertEqual(lines[call.lineno - 1:call.end_lineno], ["    run_keypad_navigation()\n"])
        # After restoring the exact reader, remove only the new helper,
        # two blank lines and its one call. Check every other byte, including
        # the seven custom workflows, process ownership and cleanup.
        projected = "".join(line for index, line in enumerate(lines)
                            if not helper.lineno - 1 <= index < helper.end_lineno + 2
                            and not call.lineno - 1 <= index < call.end_lineno)
        projected = restore_frame_reader(projected)
        self.assertEqual(hashlib.sha256(projected.encode()).hexdigest(), KEYBOARD_BEFORE_HASH)

    def test_reader_projection_rejects_an_unscoped_or_changed_window(self):
        for altered in ("", GTK_FRAME_READ * 2, GTK_FRAME_READ.replace("(index)", "(0)"),
                        GTK_FRAME_READ.replace("== kind", "!= kind")):
            with self.subTest(change=altered), self.assertRaises(AssertionError):
                restore_frame_reader(KEYBOARD_SOURCE.replace(GTK_FRAME_READ, altered))

    def test_old_multilingual_hold_page_and_shared_helpers_remain_unchanged(self):
        for name, expected in UNCHANGED_NATIVE_HASHES.items():
            with self.subTest(name=name):
                self.assertEqual(digest(definition(NATIVE, name)), expected)

    def test_digit_selection_preserves_literal_undo_and_the_historical_keypad_path(self):
        body = c_process_body(BRIDGE)
        digit_start = "    if (self->input->len > 0 && suzaku_host_ime_candidate_count() > 0 &&\n"
        start = body.index(digit_start)
        end = body.index("\n    gunichar character", start)
        region = body[start:end]
        self.assertNotIn("g_clear_pointer(&self->completion_undo", region)
        self.assertEqual(hashlib.sha256(region.encode()).hexdigest(), DIGIT_WITH_LITERAL_UNDO_HASH)
        # Only the exact removal of the premature undo reset may differ.
        historical = c_process_body(project_bridge(BRIDGE))
        # Projecting the preceding BackSpace call restores two lines, so the
        # same historical block now starts at a different byte offset.
        old_start = historical.index(digit_start)
        old_end = historical.index("\n    gunichar character", old_start)
        self.assertEqual(hashlib.sha256(historical[old_start:old_end].encode()).hexdigest(), DIGIT_REGION_HASH)
        self.assertIn("gunichar character = ibus_keyval_to_unicode(keyval);", body)
        self.assertIn("if (self->input->len == 0 && g_unichar_isdigit(character)) { return FALSE; }", body)

    def test_only_six_keypad_aliases_dispatch_after_compose(self):
        body = c_process_body(BRIDGE)
        compose = body.index("if (suzaku_ibus_engine_process_compose(self, keyval))")
        compose_end = brace_end(body, body.index("{", compose))
        aliases = re.findall(r"\bIBUS_KEY_(KP_(?:Up|Down|Left|Right|Prior|Next))\b", body)
        self.assertEqual(set(aliases), set(KEYVALS))
        for key in KEYVALS:
            self.assertGreater(body.index("IBUS_KEY_" + key), compose_end)
        self.assertEqual(set(re.findall(r"\bIBUS_KEY_(KP_\w+)\b", body)),
                         set(KEYVALS) | {"KP_Enter"})
        self.assertNotRegex(body[:compose], r"keyval\s*=\s*IBUS_KEY_(Up|Down|Left|Right|Page_Up|Page_Down)")

    def test_c_projection_only_removes_the_six_bounded_aliases(self):
        projected = project_bridge(BRIDGE)
        # A later, separately tested status-only refresh must not invalidate
        # this historical six-alias projection. Normalize only its exact block;
        # every original byte and the old baseline digest remain protected.
        old_feedback = ("    if (self->language_feedback != NULL && self->language_job == NULL) {\n"
                        "        g_clear_pointer(&self->language_feedback, g_free);\n"
                        "        suzaku_ibus_engine_render(self);\n"
                        "    }\n")
        new_feedback = old_feedback.replace("suzaku_ibus_engine_render(self);",
                                            "suzaku_ibus_engine_render_presentation(self);")
        self.assertEqual(projected.count(new_feedback), 1)
        self.assertEqual(projected.count(old_feedback), 0)
        projected = projected.replace(new_feedback, old_feedback, 1)
        for added, original in C_ALIAS_ADDITIONS:
            self.assertEqual(projected.count(added), 1)
            projected = projected.replace(added, original, 1)
        self.assertEqual(hashlib.sha256(projected.encode()).hexdigest(), BRIDGE_BEFORE_HASH)

    def test_real_owned_edit_contract_preserves_both_legacy_native_sources(self):
        companion = (ROOT / "src/linux/ibus_companion.inc.c").read_text()
        legacy_bridge, legacy_companion = checked_projection(BRIDGE, companion)
        self.assertEqual(BRIDGE.count("request[0] == 'J'"), 1)
        self.assertEqual(companion.count("static gboolean suzaku_companion_owned_action("), 1)
        self.assertNotIn("suzaku_companion_owned_action", legacy_bridge)
        self.assertNotIn("suzaku_companion_owned_action", legacy_companion)
        self.assertNotIn("ibus_engine_commit_text", COMPANION_ADDITION)
        self.assertNotIn("suzaku_ibus_engine_commit(", COMPANION_ADDITION)

    def test_owned_dispatch_projection_rejects_missing_permission_receipt_and_cleanup_changes(self):
        companion = (ROOT / "src/linux/ibus_companion.inc.c").read_text()
        mutations = [
            ("missing J", ""),
            ("duplicate J", OWNED_DISPATCH * 2),
        ]
        for before, after in (
                ("request[0] == 'J'", "request[0] == 'A'"),
                (" && client->context == suzaku_companion_context", ""),
                ("g_utf8_validate(request, (gssize)bytes_read, NULL)", "TRUE"),
                ("delivered ? suzaku_companion_snapshot() : NULL", "suzaku_companion_snapshot()"),
                ('suzaku_ipc_reply(client, "0");', 'suzaku_ipc_reply(client, "1");'),
                ("            g_free(response);\n", ""),
                ("            suzaku_host_ime_free_utf8(frame);\n", ""),
                ("        return;\n", "")):
            self.assertEqual(OWNED_DISPATCH.count(before), 1, before)
            mutations.append((before, OWNED_DISPATCH.replace(before, after, 1)))
        for name, replacement in mutations:
            with self.subTest(mutation=name), self.assertRaises(AssertionError):
                checked_projection(BRIDGE.replace(OWNED_DISPATCH, replacement, 1), companion)
        moved = BRIDGE.replace(OWNED_DISPATCH, "", 1) + OWNED_DISPATCH
        with self.assertRaises(AssertionError):
            checked_projection(moved, companion)

    def test_owned_helper_projection_rejects_weakened_scope_commits_budgets_and_cleanup(self):
        companion = (ROOT / "src/linux/ibus_companion.inc.c").read_text()
        mutations = [("missing helper", ""), ("duplicate helper", COMPANION_ADDITION * 2)]
        for before, after in (
                ("g_strcmp0(parts[0], suzaku_companion_host_id) == 0 &&", "TRUE &&"),
                ("context == suzaku_companion_context &&", "TRUE &&"),
                ("revision == suzaku_companion_revision && revision < G_MAXUINT64", "TRUE"),
                ("valid = valid && engine != NULL && !engine->private_input &&",
                 "valid = valid && engine != NULL &&"),
                ('gboolean allowed = keyboard || strcmp(action, "X") == 0;',
                 'gboolean allowed = keyboard || strcmp(action, "X") == 0 || strcmp(action, "K") == 0;'),
                ("allowed = !suzaku_ibus_engine_is_composing(engine);", "allowed = TRUE;"),
                ('gboolean undo = strcmp(action, "U") == 0;', 'gboolean undo = TRUE;'),
                ("suzaku_companion_owned_text(engine->completion_undo);", "TRUE;"),
                ("!suzaku_ibus_engine_is_composing(engine) &&", "TRUE &&"),
                ("suzaku_ibus_engine_undo_adoption(engine);", "suzaku_ibus_engine_sync_input(engine);"),
                ("#define SUZAKU_COMPANION_OWNED_MAX_REQUEST 1105", "#define SUZAKU_COMPANION_OWNED_MAX_REQUEST 1106"),
                ("#define SUZAKU_COMPANION_OWNED_MAX_TEXT_BYTES 1024", "#define SUZAKU_COMPANION_OWNED_MAX_TEXT_BYTES 2048"),
                ("#define SUZAKU_COMPANION_OWNED_MAX_TEXT_SCALARS 256", "#define SUZAKU_COMPANION_OWNED_MAX_TEXT_SCALARS 257"),
                ("            g_free(legacy);\n", ""),
                ("            g_clear_object(&current);\n", ""),
                ("    g_clear_object(&focused);\n", ""),
                ("    g_strfreev(parts);\n", ""),
                ("    return applied;\n", "    ibus_engine_commit_text(IBUS_ENGINE(engine), NULL);\n    return applied;\n")):
            # The context predicate occurs both before and after the edit; a
            # mutation of either location must not become a removable block.
            self.assertGreater(COMPANION_ADDITION.count(before), 0, before)
            mutations.append((before, COMPANION_ADDITION.replace(before, after, 1)))
        for name, replacement in mutations:
            with self.subTest(mutation=name), self.assertRaises(AssertionError):
                checked_projection(BRIDGE, companion.replace(COMPANION_ADDITION, replacement, 1))

    def test_owned_projection_cannot_hide_unrelated_legacy_source_changes(self):
        companion = (ROOT / "src/linux/ibus_companion.inc.c").read_text()
        for bridge, helper in (
                (BRIDGE.replace("    gboolean delivered = FALSE;", "    gboolean delivered = TRUE;", 1), companion),
                (BRIDGE.replace("/* complete() replaces the undo", "g_clear_pointer(&self->completion_undo, g_free); /* complete() replaces the undo", 1), companion),
                (BRIDGE, companion.replace("if (action[0] != 'D')", "if (action[0] == 'D')", 1)),
                (BRIDGE, companion.replace("subscribers->len >= 8", "subscribers->len >= 9", 1)),
                (BRIDGE, companion.replace("action[0] == 'T' && strlen(action + 1) <= 8192",
                                          "action[0] == 'T' && strlen(action + 1) <= 16384", 1))):
            self.assertNotEqual((bridge, helper), (BRIDGE, companion))
            with self.assertRaises(AssertionError):
                checked_projection(bridge, helper)

    def test_adoption_and_undo_must_be_distinct_from_ordinary_typing(self):
        companion = (ROOT / "src/linux/ibus_companion.inc.c").read_text()
        for current, weakened in (
                ("g_string_assign(self->input, self->completion_undo);", "g_string_truncate(self->input, 0);"),
                ("edit == SUZAKU_UNDO_ADOPTION", "TRUE"),
                ("changed ? SUZAKU_ADOPT : SUZAKU_INPUT", "SUZAKU_ADOPT"),
                ("suzaku_ibus_engine_sync_edit(self, SUZAKU_INPUT);", "suzaku_ibus_engine_sync_edit(self, SUZAKU_ADOPT);"),
                ("suzaku_ibus_engine_undo_adoption(self);", "suzaku_ibus_engine_sync_input(self);")):
            self.assertEqual(BRIDGE.count(current), 1)
            with self.subTest(current=current), self.assertRaises(AssertionError):
                checked_projection(BRIDGE.replace(current, weakened), companion)

    def test_native_matrix_is_six_fixed_keyvals_two_profiles_and_two_languages(self):
        node = definition(NATIVE, "check_keypad_navigation")
        self.assertTrue(same_ast(top_value(node, "cases"), ast.parse(NATIVE_CASES, mode="eval").body))
        profile = direct_loop(outer_try(node).body, "profile")
        self.assertEqual(ast.literal_eval(profile.iter), ["standard", "home-row"])
        language = direct_loop(profile.body, "language, seed, word")
        self.assertEqual(ast.literal_eval(language.iter), LANGUAGES)
        case = direct_loop(language.body, "label, key, kind, forward")
        self.assertEqual(ast.unparse(case.iter), "cases")
        self.assert_has_statement(node, "assert checked == 24")
        self.assertEqual(sum(isinstance(item, ast.AugAssign) and ast.unparse(item) == "checked += 1"
                             for item in ast.walk(node)), 1)

    def test_native_boundary_checks_observe_fresh_snapshots_without_adoption(self):
        node = definition(NATIVE, "check_keypad_navigation")
        unchanged = definition(ast.Module(body=node.body, type_ignores=[]), "unchanged")
        for text in ["baseline = watch.latest", "current = Watch()",
                     "assert current.latest == baseline, (key, baseline, current.latest)",
                     "assert not peer.commits"]:
            self.assert_has_statement(unchanged, text)
        for text in [
            'assert not peer.process_key_event(key), "empty keypad navigation belongs to the app"',
            'assert total > 6, "keypad page fixture must retain multiple pages"',
            'unchanged(peer, key)',
            'assert peer.process_key_event(IBus.KEY_BackSpace)',
            'wait(lambda: watch.latest["seed"] == seed, "keypad boundary preserves adoption undo")',
            'assert not peer.process_key_event(key, 80, mask)',
            'assert watch.latest == baseline and not peer.commits',
        ]:
            self.assert_has_statement(node, text)
        modifiers = only((item for item in ast.walk(node) if isinstance(item, ast.For)
                          and ast.unparse(item.target) == "mask"), "keypad application modifier loop")
        self.assertEqual(ast.unparse(modifiers.iter),
                         "[IBus.ModifierType.CONTROL_MASK, IBus.ModifierType.MOD1_MASK, "
                         "IBus.ModifierType.SUPER_MASK]")

    def test_gtk_matrix_adds_four_physical_flows_without_changing_old_totals(self):
        node = definition(KEYBOARD, "run_keypad_navigation")
        self.assertEqual(ast.literal_eval(top_value(node, "cases")), LANGUAGES)
        language = direct_loop(outer_try(node).body, "language, seed, word")
        self.assertEqual(ast.unparse(language.iter), "cases")
        mode = direct_loop(language.body, "mode")
        self.assertEqual(ast.literal_eval(mode.iter), ["rows", "pages"])
        for text in ["keyboard.locks(num=False)", "keyboard.type(seed)",
                     "initial, keymap = keyboard.state(), keyboard.map()",
                     "assert new_checked == 4, new_checked",
                     "assert passed == initial_passed + 4, passed"]:
            self.assert_has_statement(node, text)
        physical = {item.value for item in ast.walk(node) if isinstance(item, ast.Constant)
                    and isinstance(item.value, str) and re.fullmatch(r"KP_\d", item.value)}
        self.assertEqual(physical, {"KP_2", "KP_4", "KP_6", "KP_8", "KP_3", "KP_9"})
        self.assertFalse(any(isinstance(item, ast.Attribute) and item.attr == "process_key_event"
                             or isinstance(item, ast.Constant) and item.value == "ProcessKeyEvent"
                             for item in ast.walk(node)))

    def test_gtk_movement_and_boundaries_keep_real_editor_focus_and_empty_buffer(self):
        node = definition(KEYBOARD, "run_keypad_navigation")
        for name in ["unchanged", "move"]:
            helper = definition(ast.Module(body=node.body, type_ignores=[]), name)
            self.assert_has_statement(helper, "keyboard.press(key)")
            self.assert_has_statement(helper, "baseline = fresh_snapshot()")
            self.assert_has_statement(helper, "current = fresh_snapshot()")
            self.assert_has_statement(helper, "assert x.focused() == window and editor.poll() is None")
        self.assert_has_statement(node, "assert current == baseline, (label, baseline, current)")
        for text in ['qa.save_document(x, document, "")', 'qa.choose_number(x, word)',
                     'keyboard.press("BackSpace")', 'expect(seed)', 'keyboard.press(" ")',
                     'expect(word + " ")']:
            self.assert_has_statement(node, text)
        self.assert_has_statement(node,
            'finish(word + " ", f"{language} NumLock-off keypad {mode}: '
            'boundaries/moves/undo/Space/single commit", initial, keymap)')

    def test_new_helpers_keep_existing_wait_limits_and_use_no_draft_injection(self):
        for tree, name in [(NATIVE, "check_keypad_navigation"), (KEYBOARD, "run_keypad_navigation")]:
            with self.subTest(name=name):
                node = definition(tree, name)
                for call in (item for item in ast.walk(node) if isinstance(item, ast.Call)):
                    if isinstance(call.func, ast.Name) and call.func.id == "action":
                        self.fail("New keypad fixtures must navigate with actual key events")
                    if (isinstance(call.func, ast.Name) and call.func.id == "wait"
                            or isinstance(call.func, ast.Attribute) and call.func.attr == "wait"):
                        self.assertEqual(len(call.args), 2)
                        self.assertFalse(call.keywords)


if __name__ == "__main__":
    unittest.main()
