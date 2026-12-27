#!/usr/bin/env python3
"""Check the stored documents and the file list in headless Chromium."""
import argparse
import functools
import http.server
import pathlib
import sys
import threading

from e2e_chromium import WEB_ROOT, IsolatedHandler

SAMPLE = (
    WEB_ROOT.parent
    / "architecture/rust-port/receipts/2026-11-15-live-extrusion-edit/cube.opd"
)
CHROMIUM = ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"]
if sys.platform == "linux":
    CHROMIUM += ["--use-angle=vulkan", "--enable-features=Vulkan", "--no-sandbox"]
READY = "() => Boolean(window.__OBLIKOVATI_WEB__)"
HAS_DOCUMENT = """async () =>
    (await window.__OBLIKOVATI_WEB__.status()).status.openDocuments >= 1"""

def serve():
    handler = functools.partial(IsolatedHandler, directory=str(WEB_ROOT))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def boot(page):
    page.wait_for_function(READY, timeout=60000)


def is_error(message):
    """A browser asks for a tab icon, and the page has none."""
    return message.type == "error" and not message.location.get("url", "").endswith("/favicon.ico")


def answer(page, name, accept):
    """Tap the button and answer the question of the page."""
    page.once("dialog", lambda dialog: dialog.accept() if accept else dialog.dismiss())
    page.get_by_role("button", name=name).tap()


def check_open_file_is_safe(page):
    """An open document keeps its file: no removal and no silent replacement."""
    page.get_by_role("button", name="Files").tap()
    answer(page, "Delete cube.opd", accept=True)
    page.get_by_text("close the document first").wait_for()
    for accept, text in [(True, "NOT added: cube.opd"), (False, "0 files added")]:
        with page.expect_file_chooser() as chooser:
            page.get_by_role("button", name="Add files…").tap()
        page.once("dialog", lambda dialog, yes=accept: dialog.accept() if yes else dialog.dismiss())
        chooser.value.set_files(str(SAMPLE))
        page.get_by_text(text).wait_for()
    page.get_by_role("button", name="Close").tap()


def save_new_part(page):
    """The Save command of the application itself; the page then loads again at once."""
    page.keyboard.press("Control+n")
    page.wait_for_timeout(1500)
    page.keyboard.press("Control+s")
    page.wait_for_timeout(1500)
    page.keyboard.press("Enter")
    page.wait_for_timeout(500)


def check_files(page):
    """Add a file with a folder, open it, load the page again, and copy the file out."""
    page.get_by_role("button", name="Files").tap()
    with page.expect_file_chooser() as chooser:
        page.get_by_role("button", name="Add files…").tap()
    chooser.value.set_files(str(SAMPLE))
    page.get_by_text("1 file added").wait_for()
    page.get_by_text("Kept in this browser").wait_for()
    page.get_by_role("button", name="Open cube.opd").tap()
    page.wait_for_function(HAS_DOCUMENT)
    check_open_file_is_safe(page)
    save_new_part(page)

    page.reload(wait_until="domcontentloaded")
    boot(page)
    page.get_by_role("button", name="Files").tap()
    page.get_by_text("cube.opd").wait_for()
    page.get_by_text("Part2.opd").wait_for()
    # A test cannot answer the share sheet of the system, thus it takes the download.
    page.evaluate("() => { navigator.canShare = undefined; }")
    with page.expect_download() as download:
        page.get_by_role("button", name="Copy out cube.opd").tap()
    copied = pathlib.Path(download.value.path()).read_bytes()
    assert copied == SAMPLE.read_bytes(), "expected the same bytes after a reload"
    page.get_by_role("button", name="Open cube.opd").tap()
    page.wait_for_function(HAS_DOCUMENT)


def check_second_page(context, url):
    """A second page must not replace the files of the first one."""
    page = context.new_page()
    page.goto(url, wait_until="domcontentloaded")
    boot(page)
    page.get_by_text("open in another tab").first.wait_for()
    page.close()


def run(playwright, url, shots):
    browser = playwright.chromium.launch(headless=True, channel="chromium", args=CHROMIUM)
    size = {"width": 1180, "height": 820}
    context = browser.new_context(viewport=size, device_scale_factor=2, has_touch=True)
    page = context.new_page()
    failures = []
    page.on("pageerror", lambda error: failures.append(str(error)))
    page.on("console", lambda m: failures.append(m.text) if is_error(m) else None)
    page.goto(url, wait_until="domcontentloaded")
    boot(page)
    check_files(page)
    if shots:
        page.wait_for_timeout(1500)
        page.screenshot(path=str(shots / "stored_part.png"))
    check_second_page(context, url)
    browser.close()
    assert not failures, f"unexpected page errors: {failures}"


def main():
    from playwright.sync_api import sync_playwright

    parser = argparse.ArgumentParser()
    parser.add_argument("--screenshot-dir", type=pathlib.Path, default=None)
    shots = parser.parse_args().screenshot_dir
    if shots:
        shots.mkdir(parents=True, exist_ok=True)
    server = serve()
    try:
        with sync_playwright() as playwright:
            run(playwright, f"http://127.0.0.1:{server.server_address[1]}/", shots)
    finally:
        server.shutdown()
    print("files: OK")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"E2E FAILED: {exc}", file=sys.stderr)
        sys.exit(1)
