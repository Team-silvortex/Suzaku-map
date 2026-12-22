"""Embedded GTK companion for the Rust credential command. No network or key access."""

import base64
import datetime
import json
import locale
import os
import sys
import time

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf, GLib, Gtk, Pango

ZH = (locale.getlocale()[0] or "").lower().startswith("zh")
OK = Gtk.ResponseType.OK
CANCEL = Gtk.ResponseType.CANCEL


def tr(en, zh):
    return zh if ZH else en


def label(box, text, large=False):
    view = Gtk.Label(xalign=0)
    view.set_max_width_chars(56)
    view.set_line_wrap(True)
    view.set_line_wrap_mode(Pango.WrapMode.WORD_CHAR)
    if large:
        view.set_markup('<span size="large" weight="bold">' + GLib.markup_escape_text(text) + "</span>")
    else:
        view.set_text(text)
    box.pack_start(view, False, False, 0)
    return view


def pixbuf(pixels, width, height):
    buf = bytearray(len(pixels) * 3)
    buf[::3] = buf[1::3] = buf[2::3] = pixels
    return GdkPixbuf.Pixbuf.new_from_bytes(
        GLib.Bytes.new(bytes(buf)), GdkPixbuf.Colorspace.RGB, False, 8, width, height, width * 3
    )


def camera(dialog, box):
    # Camera access starts only on a user action. No file or network source.
    preview = Gtk.Image()
    box.pack_start(preview, False, False, 0)
    state = label(box, tr("Center one Suzaku QR code in the frame.", "将一个朱雀二维码对准取景框。"))
    start = Gtk.Button.new_with_label(tr("Start local camera", "开启本机相机"))
    box.pack_start(start, False, False, 0)
    pipe = None

    def stop():
        nonlocal pipe
        if pipe is not None:
            pipe.set_state(Gst.State.NULL)
            pipe = None
        preview.clear()
        start.set_sensitive(True)

    def fail():
        stop()
        state.set_text(tr("Camera unavailable. Check access and GStreamer.", "相机不可用，请检查权限及 GStreamer。"))
        return False

    def tick():
        if pipe is None:
            return False
        if pipe.get_bus().pop_filtered(Gst.MessageType.ERROR | Gst.MessageType.EOS):
            return fail()
        sample = pipe.get_by_name("sink").emit("try-pull-sample", 0)
        if sample is None:
            return True
        buf = sample.get_buffer()
        if buf.get_size() != 640 * 480:
            return fail()
        data = buf.extract_dup(0, buf.get_size())
        preview.set_from_pixbuf(pixbuf(data, 640, 480).scale_simple(480, 360, GdkPixbuf.InterpType.BILINEAR))
        try:
            sys.stdout.buffer.write(data)
            sys.stdout.buffer.flush()
            if sys.stdin.buffer.read(1) == b".":
                return True
        except BrokenPipeError:
            pass
        dialog.response(OK)
        return False

    def begin(_):
        nonlocal pipe, Gst
        try:
            gi.require_version("Gst", "1.0")
            from gi.repository import Gst
            Gst.init(None)
            pipe = Gst.parse_launch(
                "v4l2src ! videoconvert ! videoscale add-borders=true ! "
                "video/x-raw,format=GRAY8,width=640,height=480,pixel-aspect-ratio=1/1 ! "
                "appsink name=sink max-buffers=1 drop=true sync=false"
            )
            if pipe.set_state(Gst.State.PLAYING) == Gst.StateChangeReturn.FAILURE:
                return fail()
            start.set_sensitive(False)
            GLib.timeout_add(160, tick)
        except (ImportError, ValueError, GLib.Error):
            fail()

    Gst = None
    start.connect("clicked", begin)
    return stop


def main(request):
    mode = request["mode"]
    dialog = Gtk.Dialog(title=tr("Suzaku · Offline pairing", "朱雀 · 离线配对"))
    dialog.set_border_width(16)
    dialog.set_position(Gtk.WindowPosition.CENTER)
    box = dialog.get_content_area()
    box.set_spacing(12)
    dialog.add_button(tr("Cancel", "取消"), CANCEL)
    stop = None
    if mode == "scan":
        label(box, tr("Scan the other screen in person", "请当面扫描对方屏幕"), True)
        stop = camera(dialog, box)
    elif mode in ("invite", "sealed"):
        invite = mode == "invite"
        label(box, tr("Your pairing code" if invite else "Encrypted credential",
                      "你的配对码" if invite else "加密凭证") + "   " + request["code"], True)
        edge = request["edge"]
        size = edge * max(1, 398 // edge)
        modules = pixbuf(base64.b64decode(request["pixels"], validate=True), edge, edge)
        picture = Gtk.Image.new_from_pixbuf(modules.scale_simple(size, size, GdkPixbuf.InterpType.NEAREST))
        box.pack_start(picture, False, False, 0)
        label(box, tr("Compare the code in person. Keep both screens private.",
                      "请当面核对上方短码，不要录屏、截图或远程共享屏幕。"))
        if invite:
            dialog.add_button(tr("Scan encrypted reply", "扫码接收加密凭证"), OK)
        else:
            dialog.get_widget_for_response(CANCEL).hide()
            dialog.get_widget_for_response(CANCEL).set_no_show_all(True)
            dialog.add_button(tr("Done", "完成"), OK)
    elif mode in ("share", "import", "start-share", "start-import"):
        sharing = mode in ("share", "start-share")
        label(box, tr("Share a credential?" if sharing else "Import a credential?",
                      "确定分享凭证？" if sharing else "确定导入凭证？"), True)
        if "target" in request:
            label(box, request["target"])
        if sharing:
            label(box, tr(
                "Share only credentials you may distribute. The other device can make independent "
                "requests at your expense. A modified client could expose the token. You cannot "
                "recall a copy here. Revoke it at the provider. A local record will be kept.",
                "仅可分享获准分发的凭证。对方可独立调用，费用可能由你承担。修改过的客户端可能提取令牌。"
                "已导入的副本无法远程收回，请到服务商处撤销。本机会留下出码记录。"))
        else:
            label(box, tr(
                "Only accept an authorized credential from someone you trust. Verify the complete "
                "service URL. Future cloud use can send text to that service and incur charges. "
                "Import creates a new entry without enabling cloud input or replacing a saved key.",
                "只接收可信来源且获准分发的凭证。请核对完整地址，未来启用后文字可能发给该服务并产生费用。"
                "此次只新增本机凭证，不覆盖原凭证，也不开启云输入。"))
            if "slot" in request:
                label(box, "keyring:" + request["slot"])
        if mode.startswith("start-"):
            dialog.add_button(tr("Continue", "继续"), OK)
        else:
            label(box, request["code"], True)
            verify = Gtk.CheckButton.new_with_label(tr("I verified the matching code and authorization",
                                                      "我已当面核对短码，并确认有权分发或使用"))
            box.pack_start(verify, False, False, 0)
            approve = dialog.add_button(tr("Generate QR" if sharing else "Import",
                                           "生成分享码" if sharing else "确认导入"), OK)
            approve.set_sensitive(False)
            verify.connect("toggled", lambda widget: approve.set_sensitive(widget.get_active()))
    elif mode == "history":
        label(box, tr("Codes issued on this device", "本机生成的分享码"), True)
        label(box, tr("Last 50 · Local time · Pairing → Transfer · Import unconfirmed",
                      "最近 50 条 · 本地时间 · 配对码 → 分享码 · 不代表已导入"))
        scroll = Gtk.ScrolledWindow()
        scroll.set_size_request(500, 285)
        events = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        for event in request["events"]:
            date = datetime.datetime.fromtimestamp(event["generated"]).strftime("%Y-%m-%d %H:%M")
            label(events, date + "    " + event["recipient"] + " → " + event["transfer"])
        if not request["events"]:
            label(events, tr("No codes issued.", "暂无分享记录"))
        scroll.add(events)
        box.pack_start(scroll, True, True, 0)
        dialog.get_widget_for_response(CANCEL).set_label(tr("Close", "关闭"))
    else:
        return 1

    if "expires" in request:
        clock = label(box, "")
        end = time.monotonic() + min(180, request["expires"] - time.time())

        def update():
            left = int(min(end - time.monotonic(), request["expires"] - time.time()))
            if left <= 0:
                dialog.response(CANCEL)
                return False
            clock.set_text(tr("Expires in ", "剩余时间 ") + str(left) + " s")
            return True

        if end <= time.monotonic():
            return 2
        GLib.timeout_add(250, update)
    dialog.set_default_response(CANCEL)
    dialog.show_all()
    try:
        result = dialog.run()
        return 0 if result == OK or mode == "history" else 2
    finally:
        if stop:
            stop()
        dialog.destroy()


if __name__ == "__main__":
    sys.exit(main(json.loads(sys.stdin.buffer.readline(65536))))
