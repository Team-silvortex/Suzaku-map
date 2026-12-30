"""Exact source-only projection of owned J edits and literal re-adoption.

Verify the exact J entry, helper and two bounded undo changes before checking
both pre-J source hashes. This does not run C or open IBus.
"""
import hashlib
from pathlib import Path


# Captured from the committed sources before the J-only additions. Existing
# legacy guards keep their own older hashes and additional exact projections.
BRIDGE_BEFORE_SHA256 = "61b117525190f43b8999a2e4b3ee9408777aa603d9bb7b22d05b288dfa9daedb"
COMPANION_BEFORE_SHA256 = "478c8f80c0bddbe7dc5c0da7693ab419a0f83f0b395279b1dc4c34bb83c49851"
BRIDGE_ANCHOR = """    if (bytes_read > 0 && request[0] == 'V') {
        delivered = suzaku_presentation_request(request, bytes_read);
"""
BRIDGE_SUCCESSOR = """    } else if (bytes_read > 1 && bytes_read < 128 && request[0] == 'E' &&
        client->context == suzaku_companion_context &&
        g_utf8_validate(request, (gssize)bytes_read, NULL)) {
"""
OWNED_DISPATCH = """    } else if (bytes_read > 1 && bytes_read <= SUZAKU_COMPANION_OWNED_MAX_REQUEST &&
        request[0] == 'J' && client->context == suzaku_companion_context &&
        g_utf8_validate(request, (gssize)bytes_read, NULL)) {
        delivered = suzaku_companion_owned_action(request + 1);
        /* Freeze the resulting frame synchronously on the owning IBus thread.
         * Its bounded output is written asynchronously by the existing IPC
         * writer, never assembled from a later subscription notification. */
        char *frame = delivered ? suzaku_companion_snapshot() : NULL;
        if (frame != NULL) {
            gchar *response = g_strconcat("1", frame, NULL);
            suzaku_ipc_reply(client, response);
            g_free(response);
            suzaku_host_ime_free_utf8(frame);
        } else {
            suzaku_ipc_reply(client, "0");
        }
        return;
"""
COMPANION_ADDITION = r'''
/* A distinct opcode is mandatory: an older host must reject J, never apply an
 * A/E edit for which it cannot return this connection's authoritative result.
 * The new envelope explicitly binds both input-field context and revision. */
#define SUZAKU_COMPANION_OWNED_MAX_REQUEST 1105
#define SUZAKU_COMPANION_OWNED_MAX_TEXT_BYTES 1024
#define SUZAKU_COMPANION_OWNED_MAX_TEXT_SCALARS 256

static gboolean suzaku_companion_owned_u64(const gchar *text, guint64 *value) {
    if (text == NULL || text[0] == '\0' ||
        (text[0] == '0' && text[1] != '\0')) { return FALSE; }
    for (const gchar *p = text; *p != '\0'; p++) {
        if (*p < '0' || *p > '9') { return FALSE; }
    }
    return g_ascii_string_to_unsigned(text, 10, 0, G_MAXUINT64, value, NULL);
}

static gboolean suzaku_companion_owned_host(const gchar *host) {
    if (host == NULL || strlen(host) != 36) { return FALSE; }
    for (gsize i = 0; i < 36; i++) {
        if (i == 8 || i == 13 || i == 18 || i == 23) {
            if (host[i] != '-') { return FALSE; }
        } else if (!((host[i] >= '0' && host[i] <= '9') ||
                     (host[i] >= 'a' && host[i] <= 'f'))) { return FALSE; }
    }
    return TRUE;
}

static gboolean suzaku_companion_owned_text(const gchar *text) {
    if (strlen(text) > SUZAKU_COMPANION_OWNED_MAX_TEXT_BYTES ||
        !g_utf8_validate(text, -1, NULL) ||
        g_utf8_strlen(text, -1) > SUZAKU_COMPANION_OWNED_MAX_TEXT_SCALARS) { return FALSE; }
    for (const gchar *p = text; *p != '\0'; p = g_utf8_next_char(p)) {
        if (g_unichar_iscntrl(g_utf8_get_char(p))) { return FALSE; }
    }
    return TRUE;
}

/* The previous seed belongs to the focused engine and can be longer than
 * an owned edit permits. Never expose it or consume it on rejection. */
static gboolean suzaku_companion_can_undo_adoption(SuzakuIBusEngine *engine) {
    return engine->input->len > 0 &&
        !suzaku_ibus_engine_is_composing(engine) &&
        engine->completion_undo != NULL && engine->completion_undo[0] != '\0' &&
        strcmp(engine->completion_undo, engine->input->str) != 0 &&
        suzaku_companion_owned_text(engine->completion_undo);
}

/* Called only from the same main-context IPC dispatch as physical input.
 * Validation happens before selection/Compose/adoption state can be touched.
 * Reuse owning-engine semantics; do not synthesize keys or output a commit. */
static gboolean suzaku_companion_owned_action(const char *request) {
    gchar **parts = g_strsplit(request, " ", 4);
    guint64 context = 0;
    guint64 revision = 0;
    gboolean valid = g_strv_length(parts) == 4 &&
        suzaku_companion_owned_host(parts[0]) &&
        g_strcmp0(parts[0], suzaku_companion_host_id) == 0 &&
        suzaku_companion_owned_u64(parts[1], &context) &&
        context == suzaku_companion_context &&
        suzaku_companion_owned_u64(parts[2], &revision) &&
        revision == suzaku_companion_revision && revision < G_MAXUINT64;
    GObject *focused = g_weak_ref_get(&suzaku_last_focused_engine);
    SuzakuIBusEngine *engine = (SuzakuIBusEngine *)focused;
    valid = valid && engine != NULL && !engine->private_input &&
        !engine->bypass_input && suzaku_ibus_engine_is_focused(IBUS_ENGINE(engine));
    gboolean applied = FALSE;
    if (valid) {
        const gchar *action = parts[3];
        guint64 index = 0;
        gboolean undo = strcmp(action, "U") == 0;
        gboolean backspace = strcmp(action, "B") == 0;
        gboolean keyboard = backspace || strcmp(action, "S") == 0;
        gboolean allowed = keyboard || strcmp(action, "X") == 0;
        if (action[0] == 'N' || action[0] == 'D') {
            allowed = engine->input->len > 0 &&
                suzaku_companion_owned_u64(action + 1, &index) &&
                index < suzaku_host_ime_candidate_count();
        } else if (action[0] == 'T') {
            allowed = suzaku_companion_owned_text(action + 1);
        } else if (undo || (backspace && engine->completion_undo != NULL &&
                            !suzaku_ibus_engine_is_composing(engine))) {
            /* B cancels Compose before considering undo. U must do neither
             * that nor ordinary character deletion when undo is unavailable. */
            allowed = suzaku_companion_can_undo_adoption(engine);
        }
        if (allowed && strcmp(action, "S") == 0) {
            /* A pending Compose sequence can emit several scalars on Space,
             * but its private state is not present in the public frame. Do
             * not let an automation request complete that unknown result.
             * Reject without cancelling it; physical/E input stays unchanged. */
            allowed = !suzaku_ibus_engine_is_composing(engine);
            if (allowed) {
                char *completion = suzaku_host_ime_completion_text_utf8(TRUE);
                const gchar *text = completion != NULL ? completion : engine->input->str;
                allowed = strlen(text) < SUZAKU_COMPANION_OWNED_MAX_TEXT_BYTES &&
                    g_utf8_strlen(text, -1) < SUZAKU_COMPANION_OWNED_MAX_TEXT_SCALARS;
                suzaku_host_ime_free_utf8(completion);
            }
        }
        if (allowed) {
            if (undo) {
                suzaku_ibus_engine_undo_adoption(engine);
                applied = TRUE;
            } else {
                gchar *legacy = g_strdup_printf("%s %s %s", parts[0], parts[2], action);
                applied = keyboard ? suzaku_companion_keyboard_action(legacy) :
                    suzaku_companion_action(legacy);
                g_free(legacy);
            }
            /* Do not claim a receipt if the target retired while executing.
             * Failure is uncertain, not a promise that no edit occurred. */
            GObject *current = g_weak_ref_get(&suzaku_last_focused_engine);
            applied = applied && current == focused &&
                context == suzaku_companion_context &&
                suzaku_companion_revision > revision && !engine->private_input &&
                !engine->bypass_input && suzaku_ibus_engine_is_focused(IBUS_ENGINE(engine));
            g_clear_object(&current);
        }
    }
    g_clear_object(&focused);
    g_strfreev(parts);
    return applied;
}
'''


def project_reviewed_language(source):
    """Verify each K addition before recovering the J-only bridge."""
    additions = (
        ("if (operation == 'K'", "if (operation != 'S')",
         "ced97a50f6b0d6bfd26ad6b3000f9183169910718fdd53bfa40396dd9daab52b"),
        ("    if (client->input->data[0] == 'K')",
         "    unsigned int previous_language = suzaku_host_ime_language_kind();\n"
         "    char *response = suzaku_host_ime_control_poll_utf8(client->control_job);",
         "95bb067919d984abc8f4fc2509f6a681c40e70ad1afeba9a4527ff9ad5d69299"),
        ("    /* K is distinct from tray L:", "    if (suzaku_ibus_is_control_request(request, bytes_read)) {",
         "add69b4ed12f543c7f33ead0efc1b6be6234aaecd4020bd0a30b2ead3a8fe1a9"),
    )
    for begin, end, digest in additions:
        if source.count(begin) != 1 or source.count(end) != 1:
            raise AssertionError("Reviewed language dispatch must be present exactly once")
        first, last = source.index(begin), source.index(end)
        if hashlib.sha256(source[first:last].encode()).hexdigest() != digest:
            raise AssertionError("Reviewed language dispatch changed")
        source = source[:first] + source[last:]
    return source


def project_metadata_publisher(source):
    """Both the bridge and companion used to publish only cursor changes."""
    if source.count("suzaku_companion_publish_metadata") != 2:
        raise AssertionError("Expected a metadata publisher and one remaining call")
    return source.replace("suzaku_companion_publish_metadata", "suzaku_companion_publish_geometry")


def project_prediction_tick(source):
    poll = """    const gboolean changed = suzaku_host_ime_poll_prediction();
    if (changed) {
"""
    end = """    if (!suzaku_host_ime_prediction_pending()) {
"""
    notice = """        /* A timeout, empty response or corroboration may change only the
         * header. Keep the revision and any in-progress candidate gesture. */
        if (!changed) { suzaku_companion_publish_metadata(); }
"""
    if source.count(poll) != 1 or source.count(end + notice) != 1:
        raise AssertionError("Expected a status-only publication when prediction finishes")
    source = source.replace(poll, "    if (suzaku_host_ime_poll_prediction()) {\n", 1)
    return project_metadata_publisher(source.replace(end + notice, end, 1))


def project_registration_icon(source):
    """Undo only the 0.11.6 icon argument, null check and registration metadata."""
    edits = (
        ("""int suzaku_linux_ibus_run(
    const char *component_name, const char *engine_name, const char *version,
    const char *icon) {
    if (component_name == NULL || engine_name == NULL || version == NULL || icon == NULL) {
""", """int suzaku_linux_ibus_run(
    const char *component_name, const char *engine_name, const char *version) {
    if (component_name == NULL || engine_name == NULL || version == NULL) {
"""),
        ('        "https://github.com/Team-silvortex/Suzaku-map",\n        component_command,',
         '        "https://github.com/chiharu-kiryu/Suzaku-map",\n        component_command,'),
        ('        "Suzaku contributors",\n        icon,\n        "default");',
         '        "Suzaku contributors",\n        "input-keyboard",\n        "default");'),
    )
    for current, previous in edits:
        if source.count(current) != 1:
            raise AssertionError("Expected the exact IBus icon registration once")
        source = source.replace(current, previous, 1)
    return source


def project_completion_edits(source):
    """Verify the shared sync path and its only two callers before recovering plain input."""
    edits = (
        ("extern bool suzaku_host_ime_completion_edit_utf8(const char *text, bool undo);\n", ""),
        ("""typedef enum {
    SUZAKU_INPUT, SUZAKU_ADOPT, SUZAKU_UNDO_ADOPTION
} SuzakuSpellingEdit;

static void suzaku_ibus_engine_sync_edit(SuzakuIBusEngine *self, SuzakuSpellingEdit edit) {
""", "static void suzaku_ibus_engine_sync_input(SuzakuIBusEngine *self) {\n"),
        ("""    } else if (edit != SUZAKU_INPUT) {
        suzaku_host_ime_completion_edit_utf8(self->input->str, edit == SUZAKU_UNDO_ADOPTION);
""", ""),
        ("""static void suzaku_ibus_engine_sync_input(SuzakuIBusEngine *self) {
    suzaku_ibus_engine_sync_edit(self, SUZAKU_INPUT);
}

static void suzaku_ibus_engine_undo_adoption(SuzakuIBusEngine *self) {
    g_string_assign(self->input, self->completion_undo);
    suzaku_ibus_engine_sync_edit(self, SUZAKU_UNDO_ADOPTION);
}

""", ""),
        ("    suzaku_ibus_engine_sync_edit(self, changed ? SUZAKU_ADOPT : SUZAKU_INPUT);\n",
         "    suzaku_ibus_engine_sync_input(self);\n"),
        ("            suzaku_ibus_engine_undo_adoption(self);\n",
         "            g_string_assign(self->input, self->completion_undo);\n"
         "            suzaku_ibus_engine_sync_input(self);\n"),
    )
    for current, previous in edits:
        if source.count(current) != 1:
            raise AssertionError("Expected each exact candidate adoption and undo edit once")
        source = source.replace(current, previous, 1)
    return source


def project_lookup_callbacks(source):
    """Require every stock lookup publication and callback guard before projecting them out."""
    edits = [
        ("    gboolean lookup_published;\n", ""),
        ("""/* Stock panel callbacks carry no draft revision. Revoke them when hiding the
 * table, without disabling hardware navigation in the native presentation. */
static void suzaku_ibus_engine_hide_lookup(IBusEngine *engine) {
    ((SuzakuIBusEngine *)engine)->lookup_published = FALSE;
    ibus_engine_hide_lookup_table(engine);
}

""", ""),
        ("""    self->lookup_published = TRUE;
    ibus_engine_update_lookup_table(engine, table, TRUE);
""", "    ibus_engine_update_lookup_table(engine, table, TRUE);\n"),
        ("""    if (!self->lookup_published || !suzaku_ibus_engine_is_focused(engine) ||
        self->bypass_input || button != 1 ||
""", "    if (!suzaku_ibus_engine_is_focused(engine) || self->bypass_input || button != 1 ||\n"),
        ("""    /* Accept page-local slots and absolute rows on the published page only. */
    size_t start = suzaku_ibus_candidate_page_start();
    size_t absolute_index = index < SUZAKU_LOOKUP_PAGE_SIZE ? start + index : index;
    if (self->input->len == 0 || absolute_index >= candidate_count ||
        absolute_index < start || absolute_index - start >= SUZAKU_LOOKUP_PAGE_SIZE) {
""", """    size_t absolute_index = index;
    if (candidate_count > SUZAKU_LOOKUP_PAGE_SIZE &&
        index < SUZAKU_LOOKUP_PAGE_SIZE) {
        absolute_index = suzaku_ibus_candidate_page_start() + index;
    }
    if (self->input->len == 0 || absolute_index >= candidate_count) {
"""),
    ]
    for method, argument in [("move_selection", "-1"), ("move_selection", "1"),
                             ("change_page", "FALSE"), ("change_page", "TRUE")]:
        edits.append((
            "    SuzakuIBusEngine *self = (SuzakuIBusEngine *)engine;\n"
            f"    if (self->lookup_published) {{ suzaku_ibus_engine_{method}(self, {argument}); }}\n",
            f"    suzaku_ibus_engine_{method}((SuzakuIBusEngine *)engine, {argument});\n"))
    for current, previous in edits:
        if source.count(current) != 1:
            raise AssertionError("Expected each exact stock lookup callback change once")
        source = source.replace(current, previous, 1)
    hide = "suzaku_ibus_engine_hide_lookup(engine);"
    if source.count(hide) != 5:
        raise AssertionError("Every lookup hide must revoke stock callbacks")
    return source.replace(hide, "ibus_engine_hide_lookup_table(engine);")


def project_bridge(source):
    """Restore literal-number handling and remove the verified K/J additions."""
    source = project_lookup_callbacks(source)
    source = project_completion_edits(source)
    source = project_registration_icon(source)
    source = project_prediction_tick(source)
    number = """                /* complete() replaces the undo only when the spelling changes.
                 * A second choice of the literal row must preserve it. */
                suzaku_host_ime_select_candidate(index);
                return suzaku_ibus_engine_complete(self, FALSE);
"""
    if source.count(number) != 1:
        raise AssertionError("Expected the exact literal number adoption path")
    source = source.replace(number, """                g_clear_pointer(&self->completion_undo, g_free);
                suzaku_host_ime_select_candidate(index);
                return suzaku_ibus_engine_complete(self, FALSE);
""", 1)
    source = project_reviewed_language(source)
    framed = BRIDGE_ANCHOR + OWNED_DISPATCH + BRIDGE_SUCCESSOR
    if source.count(OWNED_DISPATCH) != 1 or source.count(framed) != 1:
        raise AssertionError("Owned edit projection requires the exact unique J dispatch")
    return source.replace(framed, BRIDGE_ANCHOR + BRIDGE_SUCCESSOR, 1)


def project_companion(source):
    """Verify the entire J helper and the exact preservation of undo on D."""
    source = project_metadata_publisher(source)
    if source.count(COMPANION_ADDITION) != 1 or not source.endswith(COMPANION_ADDITION):
        raise AssertionError("Owned edit projection requires the exact appended J helper")
    source = source[:-len(COMPANION_ADDITION)]
    adoption = """            /* A literal D re-adoption can leave the seed unchanged. Only a
             * replacement in complete() should supersede the previous undo. */
            if (action[0] != 'D') { g_clear_pointer(&engine->completion_undo, g_free); }
            suzaku_ibus_engine_reset_compose(engine);
"""
    if source.count(adoption) != 1:
        raise AssertionError("Expected the exact literal companion adoption path")
    return source.replace(adoption, """            g_clear_pointer(&engine->completion_undo, g_free);
            suzaku_ibus_engine_reset_compose(engine);
""", 1)


def checked_projection(bridge, companion):
    """Require the actual J contract and preserve all pre-existing C bytes."""
    projected = project_bridge(bridge), project_companion(companion)
    for source, expected in zip(projected, (BRIDGE_BEFORE_SHA256, COMPANION_BEFORE_SHA256)):
        if hashlib.sha256(source.encode()).hexdigest() != expected:
            raise AssertionError("Owned edit projection changed legacy native source")
    return projected


def historical_bridge(path, source):
    """Read the paired real helper without importing or executing native code."""
    path = Path(path)
    if path.name != "ibus_engine_bridge.c":
        raise AssertionError("Owned edit projection only supports the native bridge")
    companion = path.with_name("ibus_companion.inc.c").read_text()
    return checked_projection(source, companion)[0]
