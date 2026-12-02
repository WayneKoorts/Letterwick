"""Exercise an installed release with a private fixture directory. Windows only."""
import json
import os
import platform
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

import psutil
from playwright.sync_api import sync_playwright

exe, output = map(Path, sys.argv[1:3])
output.mkdir(exist_ok=True, parents=True)
report = {"os": platform.platform(), "cpu": platform.processor(),
          "logical_cpus": psutil.cpu_count(), "ram_gib": round(psutil.virtual_memory().total / 2**30, 1), "runs": []}

def sample(root):
    private = resident = 0
    for process in [root] + root.children(recursive=True):
        try:
            counters = process.memory_full_info()
            private += counters.private
            resident += counters.uss
        except psutil.NoSuchProcess:
            continue
    return [round(resident / 2**20, 1), round(private / 2**20, 1)]

def launch(pw, profile):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    env = dict(os.environ, LETTERWICK_FIXTURE_DIR=profile,
               WEBVIEW2_USER_DATA_FOLDER=str(Path(profile)/"webview"),
               WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port} --remote-debugging-address=127.0.0.1")
    app = subprocess.Popen([str(exe.resolve())], env=env)
    url = f"http://127.0.0.1:{port}"
    try:
        for _ in range(100):
            try:
                with urllib.request.urlopen(url+"/json/version", timeout=1) as response:
                    report["webview_runtime"] = json.load(response)["Browser"]
                break
            except OSError:
                time.sleep(.2)
        browser = pw.chromium.connect_over_cdp(url)
        context = browser.contexts[0]
        page = context.pages[0]
        page.set_default_timeout(12000)
        page.locator("article h2").filter(has_text="Studio walkthrough").wait_for()
        return app, browser, page
    except BaseException:
        app.terminate()
        raise

def stop(app):
    app.terminate()
    app.wait(timeout=10)

def run(pw, number):
    profile = tempfile.mkdtemp(prefix="letterwick-fixture-")
    app, browser, page = launch(pw, profile)
    root = psutil.Process(app.pid)
    btn = lambda name: page.get_by_role("button", name=name, exact=True)
    def settled():
        time.sleep(3)
        return [round(statistics.median(col),1) for col in zip(*(sample(root) for _ in range(5)))]
    try:
        page.context.set_offline(True)
        base = settled()
        readings = []
        done = threading.Event()
        def poll():
            while not done.wait(.2):
                readings.append(sample(root))
        thread = threading.Thread(target=poll,daemon=True)
        thread.start()
        try:
            page.locator('.scroll button').filter(has_text='The December edition').first.click()
            page.frame_locator('iframe').get_by_text('The December edition').wait_for()
            page.locator('.scroll button').first.click()
            btn('Create event').click()
            btn('Cancel').click()
            btn('Create event').click()
            page.get_by_label('Start',exact=True).fill('14:30')
            page.get_by_label('End',exact=True).fill('15:30')
            if number==1: page.screenshot(path=output/'editor.png')
            btn('Save event').dblclick()
            event=page.locator('.event.chosen')
            event.wait_for()
            assert '14:30' in event.inner_text()
            assert page.locator('.event').filter(has_text='Studio walkthrough').count()==1
            if number==1: page.screenshot(path=output/'calendar.png')
            btn('Back to email').click()
            if number==1: page.screenshot(path=output/'inbox.png')
            checkpoints={}
            for i in range(20):
                btn('Open event').click()
                btn('Back to email').click()
                if i+1 in (5,10,15,20): checkpoints[str(i+1)]=settled()
        finally:
            done.set()
            thread.join()
        result={"inbox":base,"peak":[max(v[i] for v in readings) for i in (0,1)],"cycles":checkpoints}
        page.locator('.scroll button').nth(1).click()
        btn('Create event').click()
        assert page.get_by_label('Title',exact=True).input_value()=='Updated floor plan'
        btn('Cancel').click()
        btn('Preferences').click()
        btn('Disable').click()
        btn('Remove').click()
        page.locator('input[type=file]').set_input_files(str(Path(__file__).resolve().parents[1]/'extensions/create-event.json'))
        btn('Disable').wait_for()
    finally:
        stop(app)
    app,browser,page=launch(pw,profile)
    try:
        page.get_by_role('button',name='Open event',exact=True).wait_for()
    finally:
        stop(app)
    return result

with sync_playwright() as pw:
    for n in range(1,4):
        report['runs'].append(run(pw,n))
        (output/'measurements.json').write_text(json.dumps(report,indent=2))
        print('Completed run',n,flush=True)

