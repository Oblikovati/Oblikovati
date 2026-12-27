#!/usr/bin/env python3
"""Check fingers and the screen keyboard in headless Chromium."""
import sys

from e2e_files_chromium import CHROMIUM, boot, serve

# The message that the page sends to the worker shows what a gesture became.
SPY = """() => {
    const send = Worker.prototype.postMessage;
    window.sent = [];
    Worker.prototype.postMessage = function (message, ...rest) {
        if (["pointer", "wheel", "key"].includes(message?.type)) window.sent.push(message);
        return send.call(this, message, ...rest);
    };
}"""


def touch(session, kind, *points):
    points = [{"x": x, "y": y, "id": i} for i, (x, y) in enumerate(points)]
    session.send("Input.dispatchTouchEvent", {"type": kind, "touchPoints": points})


def taken(page):
    return page.evaluate("() => window.sent.splice(0)")


def buttons(messages):
    return [(m["kind"], m["button"], m["shift"]) for m in messages if m.get("kind") in (0, 1)]


def check_gestures(page, session):
    page.evaluate(SPY)
    touch(session, "touchStart", (500, 400))
    touch(session, "touchEnd")
    assert buttons(taken(page)) == [(0, 0, False), (1, 0, False)], "expected a left click"
    page.get_by_role("button", name="Turn view").tap()
    touch(session, "touchStart", (500, 400))
    page.wait_for_timeout(120)
    touch(session, "touchMove", (560, 430))
    touch(session, "touchEnd")
    assert buttons(taken(page)) == [(0, 1, True), (1, 1, True)], "expected Shift + middle drag"
    page.get_by_role("button", name="Turn view").tap()
    touch(session, "touchStart", (450, 400), (550, 400))
    touch(session, "touchMove", (400, 400), (600, 400))
    touch(session, "touchEnd")
    pinch = taken(page)
    assert buttons(pinch) == [(0, 1, False), (1, 1, False)], "expected a middle drag"
    assert sum(m["deltaY"] for m in pinch if m["type"] == "wheel") < 0, "expected a zoom in"


def check_keyboard(page, session):
    page.get_by_role("button", name="Keyboard").tap()
    page.keyboard.type("5")
    page.keyboard.press("Backspace")
    keys = [(m["code"], m["key"]) for m in taken(page) if m["type"] == "key" and m["pressed"]]
    assert keys == [("", "5"), ("Backspace", "Backspace")], f"expected each key once: {keys}"
    page.keyboard.press("Enter")
    session.send("Input.imeSetComposition", {"text": "1", "selectionStart": 1, "selectionEnd": 1})
    session.send("Input.imeSetComposition", {"text": "12", "selectionStart": 2, "selectionEnd": 2})
    session.send("Input.insertText", {"text": "123"})
    page.wait_for_timeout(200)
    keys = [m["key"] for m in taken(page) if m["type"] == "key" and m["pressed"]]
    assert keys == ["Enter", "1", "2", "3"], f"expected the final text once: {keys}"
    page.get_by_role("button", name="Keyboard").tap()


def run(playwright, url):
    browser = playwright.chromium.launch(headless=True, channel="chromium", args=CHROMIUM)
    size = {"width": 1180, "height": 820}
    context = browser.new_context(viewport=size, device_scale_factor=2, has_touch=True)
    page = context.new_page()
    failures = []
    page.on("pageerror", lambda error: failures.append(str(error)))
    page.goto(url, wait_until="domcontentloaded")
    boot(page)
    page.keyboard.press("Control+n")
    page.wait_for_timeout(1500)
    session = context.new_cdp_session(page)
    check_gestures(page, session)
    check_keyboard(page, session)
    browser.close()
    assert not failures, f"unexpected page errors: {failures}"


def main():
    from playwright.sync_api import sync_playwright

    server = serve()
    try:
        with sync_playwright() as playwright:
            run(playwright, f"http://127.0.0.1:{server.server_address[1]}/")
    finally:
        server.shutdown()
    print("touch and keyboard: OK")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"E2E FAILED: {exc}", file=sys.stderr)
        sys.exit(1)
