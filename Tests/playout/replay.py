"""Optional Linux A/B test using real TailRTC and Playwright WebKit.
Run with python3 Tests/playout/replay.py --ip <local IPv4 address>
Requires a sibling tailremote checkout, CMake, OpenSSL 3, Swift, FFmpeg with
libx264 and Python Playwright with WebKit. Sends only a synthetic test frame.
"""
import argparse
import ipaddress
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
VIEWER = HERE.parents[1]


def build(directory, rtc):
    def run(*args):
        subprocess.run(args, cwd=directory, check=True)

    run('cmake', '-S', rtc, '-B', 'build', '-DTAILRTC_CRYPTO_BACKEND=openssl',
        '-DTAILRTC_BUILD_TESTS=OFF')
    run('cmake', '--build', 'build', '--parallel', '4')
    run('cc', '-DTAILRTC_CRYPTO_OPENSSL=1', '-I', rtc / 'include', '-I', rtc / 'src',
        HERE / 'sender.c', 'build/libtailrtc.a', '-lssl', '-lcrypto', '-lpthread', '-lm', '-o', 'sender')
    run('ffmpeg', '-v', 'error', '-f', 'lavfi', '-i', 'color=red:s=256x144:r=20',
        '-frames:v', '1', '-c:v', 'libx264', '-profile:v', 'baseline', '-tune', 'zerolatency',
        '-g', '1', '-f', 'h264', 'frame.h264')
    (directory / 'main.swift').write_text('print(StreamMonitor.script)\n')
    run('swiftc', VIEWER / 'Sources/TailRemoteViewer/StreamMonitor.swift', 'main.swift', '-o', 'monitor')
    return subprocess.check_output([directory / 'monitor'], text=True)


def measure(browser, directory, ip, script):
    page = browser.new_page()
    page.set_content('<div id="stage"><video id="screen" autoplay muted playsinline></video></div>'
                     '<div id="connection" hidden></div>')
    page.evaluate("""() => {
        window.logs = [];
        window.webkit = {messageHandlers:{trvStats:{postMessage: m => logs.push(m.line)}}};
        window.fetch = (_, options) => JSON.parse(options.body);
    }""")
    if script:
        page.evaluate(script)
    offer = page.evaluate("""async () => {
        window.pc = new RTCPeerConnection({iceServers:[]});
        window.channel = pc.createDataChannel('input');
        const video = document.querySelector('video');
        window.shown = 0;
        function frame(t, meta) {
            window.shown = meta.presentedFrames;
            video.requestVideoFrameCallback(frame);
        }
        video.requestVideoFrameCallback(frame);
        window.rx = pc.addTransceiver('video', {direction:'recvonly'}).receiver;
        pc.ontrack = e => { video.srcObject = new MediaStream([e.track]); video.play(); };
        await pc.setLocalDescription(await pc.createOffer());
        return fetch('/api/offer', {method:'POST', body:JSON.stringify({sdp:pc.localDescription.sdp})}).sdp;
    }""")
    with subprocess.Popen([directory / 'sender', str(ip), directory / 'frame.h264'],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as sender:
        try:
            sender.stdin.write(offer.encode())
            sender.stdin.close()
            answer = bytearray()
            for line in sender.stdout:
                if line == b'END\n':
                    break
                answer.extend(line)
            assert answer, 'TailRTC rejected offer'
            assert (b'/playout-delay' in answer) == (not script), 'Unexpected SDP negotiation'
            page.evaluate("sdp => pc.setRemoteDescription({type:'answer',sdp})", answer.decode())
            page.wait_for_function("shown > 2", timeout=6000)
            # Replay the page's receiver settings independently of actual network latency.
            rows = page.evaluate("""async () => {
                const rows = [];
                for (const target of [null, 30, null, 50, null]) {
                    rx.jitterBufferTarget = target;
                    for (let i = 0; i < 5; i++) {
                        await new Promise(resolve => setTimeout(resolve, 500));
                        (await pc.getStats()).forEach(s => {
                            if (s.type === 'inbound-rtp' && (s.kind || s.mediaType) === 'video')
                                rows.push([rx.jitterBufferTarget,s.framesDecoded,shown,s.packetsLost]);
                        });
                    }
                }
                return rows;
            }""")
        finally:
            page.close()
            if sender.poll() is None:
                sender.terminate()
    assert len(rows) == 25, rows
    stalled = []
    for i in range(0, len(rows), 5):
        target, decoded, shown, _ = rows[i]
        _, end_decoded, end_shown, loss = rows[i+4]
        print(f'  target={str(target):>4} decoded={decoded}..{end_decoded} shown={shown}..{end_shown} loss={loss}')
        assert end_decoded - decoded > 20 and loss == 0, 'Invalid test stream'
        stalled.append(end_shown == shown)
    return stalled


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--ip', type=ipaddress.IPv4Address, required=True)
    args.add_argument('--rtc', type=Path, default=VIEWER.parent / 'tailremote/tailrtc')
    options = args.parse_args()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        directory = Path(tmp)
        script = build(directory, options.rtc.resolve())
        browser = pw.webkit.launch()
        try:
            print('WebKit baseline')
            before = measure(browser, directory, options.ip, '')
            print('WebKit with StreamMonitor')
            after = measure(browser, directory, options.ip, script)
            assert not any(after), 'Viewer stopped presenting decoded frames'
            print('Baseline reproduced' if before[2] and before[4] else 'Baseline did not reproduce on this WebKit')
        finally:
            browser.close()


if __name__ == '__main__':
    main()
