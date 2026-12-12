/* Included after the engine operations. Pushes are nonblocking and bounded:
 * slow/broken readers are disconnected, never allowed to stall native typing.
 * They reconnect and receive a full current snapshot, not a replay of history. */
static char *suzaku_companion_snapshot(void) {
    if (suzaku_companion_host_id == NULL) { return NULL; }
    GObject *focused = g_weak_ref_get(&suzaku_last_focused_engine);
    gboolean private_input = focused != NULL &&
        ((SuzakuIBusEngine *)focused)->private_input;
    SuzakuIBusEngine *engine = (SuzakuIBusEngine *)focused;
    gboolean cursor_valid = engine != NULL && !private_input && engine->cursor_valid;
    IBusRectangle cursor = cursor_valid ? engine->cursor_rect : (IBusRectangle){0};
    char *frame = suzaku_host_ime_companion_snapshot_utf8(
        suzaku_companion_host_id, suzaku_companion_context,
        suzaku_companion_revision, focused != NULL, private_input,
        cursor_valid, cursor.x, cursor.y, cursor.width, cursor.height);
    g_clear_object(&focused);
    return frame;
}

static gboolean suzaku_companion_send(GSocketConnection *connection, const char *frame) {
    GSocket *socket = g_socket_connection_get_socket(connection);
    gsize length = strlen(frame);
    GError *error = NULL;
    gssize written = g_socket_send(socket, frame, length, NULL, &error);
    g_clear_error(&error);
    if (written != (gssize)length) {
        g_io_stream_close(G_IO_STREAM(connection), NULL, NULL);
        return FALSE;
    }
    return TRUE;
}

static void suzaku_companion_publish_geometry(void) {
    if (suzaku_companion_subscribers == NULL || suzaku_companion_subscribers->len == 0) { return; }
    char *frame = suzaku_companion_snapshot();
    if (frame == NULL) { return; }
    for (guint i = suzaku_companion_subscribers->len; i > 0; i--) {
        if (!suzaku_companion_send(g_ptr_array_index(suzaku_companion_subscribers, i - 1), frame)) {
            g_ptr_array_remove_index(suzaku_companion_subscribers, i - 1);
        }
    }
    suzaku_host_ime_free_utf8(frame);
}

static void suzaku_companion_publish(void) {
    suzaku_companion_revision++;
    suzaku_companion_publish_geometry();
}

static void suzaku_companion_subscribe(GSocketConnection *connection) {
    if (suzaku_companion_subscribers == NULL) { return; }
    // A reconnecting panel can replace a dead reader even without input events.
    char *frame = suzaku_companion_snapshot();
    if (frame == NULL) { return; }
    for (guint i = suzaku_companion_subscribers->len; i > 0; i--) {
        if (!suzaku_companion_send(g_ptr_array_index(suzaku_companion_subscribers, i - 1), frame)) {
            g_ptr_array_remove_index(suzaku_companion_subscribers, i - 1);
        }
    }
    if (suzaku_companion_subscribers->len >= 8) {
        g_io_stream_close(g_ptr_array_index(suzaku_companion_subscribers, 0), NULL, NULL);
        g_ptr_array_remove_index(suzaku_companion_subscribers, 0);
    }
    g_socket_set_timeout(g_socket_connection_get_socket(connection), 0);
    g_socket_set_blocking(g_socket_connection_get_socket(connection), FALSE);
    if (suzaku_companion_send(connection, frame)) {
        g_ptr_array_add(suzaku_companion_subscribers, g_object_ref(connection));
    }
    suzaku_host_ime_free_utf8(frame);
}

static gboolean suzaku_companion_action(const char *request) {
    gchar **parts = g_strsplit(request, " ", 3);
    guint64 revision = 0;
    gboolean valid = g_strv_length(parts) == 3 &&
        g_strcmp0(parts[0], suzaku_companion_host_id) == 0 &&
        g_ascii_string_to_unsigned(parts[1], 10, 0, G_MAXUINT64, &revision, NULL) &&
        revision == suzaku_companion_revision;
    GObject *focused = g_weak_ref_get(&suzaku_last_focused_engine);
    SuzakuIBusEngine *engine = (SuzakuIBusEngine *)focused;
    gboolean applied = FALSE;
    if (valid && engine != NULL && !engine->private_input) {
        const char *action = parts[2];
        guint64 index = 0;
        if (engine->input->len > 0 && (action[0] == 'K' || action[0] == 'N' || action[0] == 'D') &&
            g_ascii_string_to_unsigned(action + 1, 10, 0, G_MAXUINT64, &index, NULL) &&
            index < suzaku_host_ime_candidate_count()) {
            /* A literal D re-adoption can leave the seed unchanged. Only a
             * replacement in complete() should supersede the previous undo. */
            if (action[0] != 'D') { g_clear_pointer(&engine->completion_undo, g_free); }
            suzaku_ibus_engine_reset_compose(engine);
            suzaku_host_ime_select_candidate((size_t)index);
            if (action[0] == 'K') { applied = suzaku_ibus_engine_commit(engine, TRUE); }
            else if (action[0] == 'D') { applied = suzaku_ibus_engine_complete(engine, FALSE); }
            else { suzaku_ibus_engine_render(engine); applied = TRUE; }
        } else if (strcmp(action, "X") == 0) {
            suzaku_ibus_engine_clear(engine); applied = TRUE;
        } else if (action[0] == 'T' && strlen(action + 1) <= 8192) {
            gboolean clean = TRUE;
            for (const gchar *p = action + 1; *p != '\0'; p = g_utf8_next_char(p)) {
                if (g_unichar_iscntrl(g_utf8_get_char(p))) { clean = FALSE; break; }
            }
            if (clean) {
                g_string_assign(engine->input, action + 1);
                suzaku_ibus_engine_sync_input(engine); applied = TRUE;
            }
        }
    }
    g_clear_object(&focused);
    g_strfreev(parts);
    return applied;
}

/* Screen keys are semantic edits, not guessed full-string replacements. Keep
 * Compose cancellation, adoption undo and explicit Space selection in exactly
 * the same owning-engine path as physical keys, without injecting key events. */
static gboolean suzaku_companion_keyboard_action(const char *request) {
    gchar **parts = g_strsplit(request, " ", 3);
    guint64 revision = 0;
    gboolean valid = g_strv_length(parts) == 3 &&
        g_strcmp0(parts[0], suzaku_companion_host_id) == 0 &&
        g_ascii_string_to_unsigned(parts[1], 10, 0, G_MAXUINT64, &revision, NULL) &&
        revision == suzaku_companion_revision &&
        (strcmp(parts[2], "B") == 0 || strcmp(parts[2], "S") == 0);
    GObject *focused = g_weak_ref_get(&suzaku_last_focused_engine);
    SuzakuIBusEngine *engine = (SuzakuIBusEngine *)focused;
    gboolean applied = FALSE;
    if (valid && engine != NULL && !engine->private_input && !engine->bypass_input) {
        if (engine->input->len == 0 && !suzaku_ibus_engine_is_composing(engine)) {
            /* Empty physical keys pass through to the application. A screen
             * keyboard instead owns its draft: Space starts an exact space,
             * Backspace acknowledges a no-op without editing committed text.
             * Even the no-op publishes a fresh revision for its ACK barrier. */
            if (strcmp(parts[2], "S") == 0) {
                suzaku_ibus_engine_append_character(engine, ' ');
            } else {
                suzaku_ibus_engine_render(engine);
            }
            applied = TRUE;
        } else {
            applied = suzaku_ibus_engine_process_key_event(IBUS_ENGINE(engine),
                strcmp(parts[2], "B") == 0 ? IBUS_KEY_BackSpace : IBUS_KEY_space, 0, 0);
        }
    }
    g_clear_object(&focused);
    g_strfreev(parts);
    return applied;
}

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
                g_string_assign(engine->input, engine->completion_undo);
                suzaku_ibus_engine_sync_input(engine);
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
