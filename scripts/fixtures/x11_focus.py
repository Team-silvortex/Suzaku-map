"""Read-only X11 focus checks and diagnostics without a display dependency."""


def last_input_observations(display, processes, panel_path):
    """Capture cached values before the failure handler samples focus again."""
    # A panel exit short-circuits "panel.poll() is None and x.focused() ...".
    # In that case the XID is from an earlier check. Do not poll either again.
    panels = {index: process.returncode for index, process in enumerate(processes)
              if process.args == [str(panel_path)]}
    return {"panel_exit_codes": panels, "last_focus": getattr(display, "last_focus", None)}


def focus_ancestry(current, parent_for, *, max_depth=16):
    """Return only the focus XID and ancestors proved by ``parent_for``.

    X11's None (0) and PointerRoot (1) are not owned windows. A missing or
    failed query, invalid parent, cycle or depth limit stops traversal: no
    unknown edge can establish ownership. An already-proved ancestor remains
    usable even when the tree above it cannot be read. Callers must match the
    exact owned window, never just a shared root, and reject their real root
    window as an ownership target.
    """
    if type(max_depth) is not int or max_depth <= 0:
        raise ValueError("focus ancestry depth must be a positive integer")
    chain = []
    while type(current) is int and current > 1 and current not in chain:
        chain.append(current)
        if len(chain) >= max_depth:
            break
        try:
            current = parent_for(current)
        except Exception:
            break  # A disappearing window or failed query cannot add an edge.
    return tuple(chain)
