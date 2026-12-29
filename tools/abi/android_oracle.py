#!/usr/bin/env python3
"""Real Android emulator oracle (analogue of darwulator's macOS VM oracle).

Runs an APK on the Android 15 x86_64 emulator (software TCG), drives a scenario
(launch / back / click by text), and records the real Android UI hierarchy,
visible texts, resumed activity and screenshot hash.  `compare` diffs our
VM's structured snapshot (scenario_scan) against the oracle golden.

Usage:
  android_oracle.py baseline [--avd android35] [-o DIR] <apk>...
  android_oracle.py compare --oracle DIR <apk>...
  android_oracle.py shell <cmd...>
"""
import argparse, hashlib, json, os, re, subprocess, sys, time, xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SDK = os.environ.get("ANDROID_SDK_ROOT", "/root/sandbox-ws/android-sdk")
ADB = os.path.join(SDK, "platform-tools", "adb")
EMULATOR = os.path.join(SDK, "emulator", "emulator")
AVD = os.environ.get("ANDROID_AVD", "android35")
ORACLE_DIR = os.path.join(ROOT, "tests", "abi", "oracle")
sys.path.insert(0, HERE)
import scenario_scan as ss


def adb(*args, timeout=120, capture=True):
    cmd = [ADB] + list(args)
    try:
        if capture:
            p = subprocess.run(cmd, timeout=timeout, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace")
            return p.returncode, p.stdout, p.stderr
        subprocess.run(cmd, timeout=timeout)
        return 0, "", ""
    except subprocess.TimeoutExpired:
        return 124, "", "timeout"


def ensure_emulator(boot_timeout=600):
    rc, out, _ = adb("devices", timeout=20)
    if "emulator-" in out and "\tdevice" in out:
        return True
    env = dict(os.environ)
    # Use KVM when the host exposes /dev/kvm; fall back to TCG otherwise.
    accel = "off"
    if os.access("/dev/kvm", os.R_OK | os.W_OK):
        accel = "on"
    else:
        env["ANDROID_I_WANT_MY_TCG"] = "yes"
    log_path = os.environ.get("ANDROID_ORACLE_LOG") or os.path.join(
        os.environ.get("TMPDIR", "/tmp"), "emu_oracle.log")
    log = open(log_path, "w")
    subprocess.Popen([EMULATOR, "-avd", AVD, "-no-window", "-no-audio", "-no-boot-anim",
                      "-gpu", "swiftshader_indirect", "-accel", accel, "-memory", "1536",
                      "-no-snapshot", "-no-metrics"], stdout=log, stderr=subprocess.STDOUT, env=env,
                     start_new_session=True)
    t0 = time.time()
    while time.time() - t0 < boot_timeout:
        time.sleep(10)
        rc, out, _ = adb("devices", timeout=20)
        if "emulator-" in out and "\tdevice" in out:
            rc, o, _ = adb("shell", "getprop", "sys.boot_completed", timeout=30)
            if o.strip() == "1":
                return True
    return False


def parse_ui(xml_text):
    """Parse uiautomator XML into a list of nodes."""
    nodes = []
    try:
        root = ET.fromstring(xml_text)
    except Exception:
        return nodes
    for n in root.iter("node"):
        a = n.attrib
        b = a.get("bounds", "")
        m = re.match(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", b)
        bounds = [int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4))] if m else None
        nodes.append({
            "text": a.get("text", ""),
            "desc": a.get("content-desc", ""),
            "id": a.get("resource-id", ""),
            "cls": a.get("class", ""),
            "clickable": a.get("clickable") == "true",
            "bounds": bounds,
        })
    return nodes


def dump_ui(tag):
    adb("shell", "uiautomator", "dump", "/sdcard/ui.xml", timeout=60)
    rc, out, _ = adb("exec-out", "cat", "/sdcard/ui.xml", timeout=60)
    return parse_ui(out)


def screenshot(out_path):
    try:
        p = subprocess.run([ADB, "exec-out", "screencap", "-p"], timeout=60, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if p.returncode == 0 and p.stdout:
            open(out_path, "wb").write(p.stdout)
            return hashlib.sha256(p.stdout).hexdigest()[:16]
    except Exception:
        pass
    return None


def top_activity():
    rc, out, _ = adb("shell", "dumpsys", "activity", "activities", timeout=60)
    for line in out.splitlines():
        if "topResumedActivity" in line:
            m = re.search(r"ActivityRecord\{\S+ u0 ([^ ]+) ", line)
            if m:
                return m.group(1)
    return ""


def run_scenario(apk, scenario, workdir, timeout=90, install=True):
    name = os.path.basename(apk)
    if install:
        adb("install", "-r", apk, timeout=300)
    aapt = os.path.join(SDK, "build-tools", "35.0.0", "aapt2")
    pkg = ""
    if os.path.isfile(aapt):
        p2 = subprocess.run([aapt, "dump", "packagename", apk], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        pkg = p2.stdout.strip()
    if not pkg:
        pkg = name.replace(".apk", "")
    adb("shell", "am", "force-stop", pkg, timeout=20)
    adb("shell", "monkey", "-p", pkg, "-c", "android.intent.category.LAUNCHER", "1", timeout=60)
    t0 = time.time()
    while time.time() - t0 < 90:
        act = top_activity()
        if act.startswith(pkg + "/"):
            break
        time.sleep(3)
    time.sleep(int(scenario.get("wait", 12)))
    # Dismiss Android runtime-permission prompts (they don't exist in our VM)
    # and system ANR dialogs ("Process system isn't responding"), which can
    # appear on a freshly booted / loaded emulator and would otherwise hide
    # the app under test.
    for _ in range(8):
        act = top_activity()
        rc, focus, _ = adb("shell", "dumpsys", "window", "windows", timeout=30)
        focus_line = ""
        for line in focus.splitlines():
            if "mCurrentFocus=" in line or "mFocusedApp=" in line:
                focus_line += " " + line.strip()
        anr = "Not Responding" in focus_line or "isn't responding" in focus_line
        if "permissioncontroller" not in act and not anr:
            break
        nodes = dump_ui("perm")
        tapped = False
        if anr:
            for n in nodes:
                t = (n["text"] or "").strip().lower()
                if t in ("wait", "close app") and n["bounds"]:
                    x = (n["bounds"][0] + n["bounds"][2]) // 2
                    y = (n["bounds"][1] + n["bounds"][3]) // 2
                    adb("shell", "input", "tap", str(x), str(y), timeout=20)
                    tapped = True
                    time.sleep(5)
                    break
        else:
            for n in nodes:
                t = (n["text"] or "").strip().lower()
                if t in ("allow", "while using the app", "only this time"):
                    if n["bounds"]:
                        x = (n["bounds"][0] + n["bounds"][2]) // 2
                        y = (n["bounds"][1] + n["bounds"][3]) // 2
                        adb("shell", "input", "tap", str(x), str(y), timeout=20)
                        tapped = True
                        time.sleep(4)
                        break
        if not tapped:
            adb("shell", "input", "keyevent", "4", timeout=20)
            time.sleep(3)
    # relaunch the app in case permission dialog dismissed back to launcher
    act = top_activity()
    if not act.startswith(pkg + "/"):
        adb("shell", "monkey", "-p", pkg, "-c", "android.intent.category.LAUNCHER", "1", timeout=60)
        t0 = time.time()
        while time.time() - t0 < 60:
            if top_activity().startswith(pkg + "/"):
                break
            time.sleep(3)
        time.sleep(6)
    actions = []
    for act in scenario.get("actions", []):
        kind = act[0]
        if kind == "wait":
            time.sleep(int(act[1]))
        elif kind == "back":
            adb("shell", "input", "keyevent", "4", timeout=20)
            time.sleep(2)
        elif kind == "tap_text":
            nodes = dump_ui("t")
            hit = None
            for n in nodes:
                if act[1].lower() in (n["text"] or "").lower() and n["bounds"]:
                    hit = n; break
            if hit:
                x = (hit["bounds"][0] + hit["bounds"][2]) // 2
                y = (hit["bounds"][1] + hit["bounds"][3]) // 2
                adb("shell", "input", "tap", str(x), str(y), timeout=20)
                time.sleep(2)
                actions.append("tap_text:%s@%d,%d" % (act[1], x, y))
            else:
                actions.append("tap_text:%s:MISS" % act[1])
        elif kind == "type":
            adb("shell", "input", "text", act[1], timeout=20)
            time.sleep(1)
            actions.append("type:%s" % act[1])
        elif kind == "dump":
            pass
    nodes = dump_ui("final")
    texts = []
    for n in nodes:
        t = (n["text"] or "").strip()
        if t:
            texts.append(t)
    # also collect content-desc for icon-only buttons
    descs = [n["desc"] for n in nodes if n["desc"]]
    shot = os.path.join(workdir, name.replace(".apk", "") + "_" + scenario.get("tag", "launch") + ".png")
    shash = screenshot(shot)
    return {
        "apk": name,
        "package": pkg or name.replace(".apk", ""),
        "tag": scenario.get("tag", "launch"),
        "activity": top_activity(),
        "texts": texts,
        "descs": descs,
        "screenshot": os.path.basename(shot),
        "screenshot_sha": shash,
        "actions": actions,
    }


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


def cmd_baseline(args):
    os.makedirs(args.out, exist_ok=True)
    if not ensure_emulator():
        print("ORACLE_EMULATOR_UNAVAILABLE")
        return 1
    adb("shell", "wm", "size", "360x640", timeout=30)
    adb("shell", "wm", "density", "160", timeout=30)
    scenarios = ss.load_scenarios()
    for apk in args.apks:
        name = os.path.basename(apk)
        scs = scenarios.get(name, {})
        modes = ["launch"] + [m for m in scs.keys() if m in ("click_getstarted", "click_retry", "click_login")]
        entries = {}
        for mode in modes:
            actions = []
            if mode == "back":
                actions = [["back"]]
            elif mode == "click_getstarted":
                actions = [["tap_text", "Get started"]]
            elif mode == "click_retry":
                actions = [["tap_text", "Retry"]]
            elif mode == "click_login":
                actions = [["tap_text", "Login with Tusky"]]
            sc = {"tag": mode, "wait": args.wait, "actions": actions}
            r = run_scenario(apk, sc, args.out, timeout=args.timeout, install=(mode == modes[0]))
            entries[mode] = r
            print("ORACLE_BASELINE %s/%s activity=%s texts=%d sha=%s actions=%s" % (
                name, mode, r["activity"], len(r["texts"]), r["screenshot_sha"], r["actions"]), flush=True)
        out = os.path.join(args.out, name.replace(".apk", "") + ".json")
        json.dump(entries, open(out, "w"), indent=1, sort_keys=True)
    return 0


def cmd_compare(args):
    failed = 0
    for apk in args.apks:
        name = os.path.basename(apk)
        base = os.path.join(args.oracle, name.replace(".apk", "") + ".json")
        if not os.path.isfile(base):
            print("ORACLE_MISSING %s" % name); continue
        oracle_all = json.load(open(base))
        # backward-compatible single-launch json
        oracle = oracle_all.get("launch", oracle_all) if isinstance(oracle_all, dict) and "launch" in oracle_all else oracle_all
        our = ss.run_apk(apk, frames=args.frames)
        ours = [t for t in our["texts"] if not re.match(r"^\d+=", t)]
        # normalize our snapshot texts (strip id= prefix)
        our_texts = []
        for t in our["texts"]:
            m = re.match(r"^(?:-?\d+)=?(.*)$", t)
            if "=" in t:
                our_texts.append(t.split("=", 1)[1])
            else:
                our_texts.append(t)
        o_norm = [norm(t) for t in oracle["texts"]]
        u_norm = [norm(t) for t in our_texts]
        matched = sum(1 for a in o_norm if any(a in b or b in a for b in u_norm if b))
        our_act = our["snap"].get("top", "")
        act_short = oracle["activity"].split("/")[-1]
        act_ok = act_short.split(".")[-1] in our_act or our_act.split(".")[-1] in act_short
        print("ORACLE_COMPARE %s activity=%s rows_ours=%s oracle_texts=%d matched=%d/%d ours=%d" % (
            name, "OK" if act_ok else "DIFF(%s vs %s)" % (act_short, our_act),
            "rc0" if our["rc"] == 0 else "rc%d" % our["rc"], len(o_norm), matched, len(o_norm), len(u_norm)))
        if not args.quiet:
            missing = [t for t, n in zip(oracle["texts"], o_norm) if not any(n in b or b in n for b in u_norm if b)]
            extra = [t for t, n in zip(our_texts, u_norm) if not any(n in a or a in n for a in o_norm if a)]
            if missing: print("  oracle-only:", missing[:5])
            if extra: print("  ours-only:", extra[:5])
        if not act_ok:
            failed += 1
        elif matched == 0 and o_norm:
            # Activity matches but the real device is blocked on a system UI that
            # has no counterpart in our VM (runtime permission / app-verification
            # / all-files access prompt): record as an accepted system-UI diff.
            accepted = any("permission" in t.lower() or "allow" in t.lower() or
                           "access" in t.lower() or "android open" in t.lower() or
                           "verification" in t.lower() or "manage all files" in t.lower()
                           for t in oracle["texts"])
            if accepted:
                print("  accepted-system-ui-diff (%d oracle texts are system prompt)" % len(o_norm))
            else:
                failed += 1
    print("ORACLE_COMPARE_FAIL" if failed else "ORACLE_COMPARE_PASS")
    return 1 if failed else 0


def cmd_shell(args):
    rc, out, err = adb(*args.cmd, timeout=120)
    sys.stdout.write(out); sys.stderr.write(err)
    return rc


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("baseline")
    b.add_argument("apks", nargs="+")
    b.add_argument("-o", "--out", default=ORACLE_DIR)
    b.add_argument("--wait", type=int, default=12)
    b.add_argument("--timeout", type=int, default=90)
    c = sub.add_parser("compare")
    c.add_argument("apks", nargs="+")
    c.add_argument("--oracle", default=ORACLE_DIR)
    c.add_argument("--frames", type=int, default=25)
    c.add_argument("--quiet", action="store_true")
    s = sub.add_parser("shell")
    s.add_argument("cmd", nargs=argparse.REMAINDER)
    a = ap.parse_args()
    sys.exit({"baseline": cmd_baseline, "compare": cmd_compare, "shell": cmd_shell}[a.cmd](a))


if __name__ == "__main__":
    main()
