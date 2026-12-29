#!/usr/bin/env python3
"""Behavior coverage report: for each corpus APK, count calls into android.*
methods that are shallow (return-default DEX bodies) and generic-stub calls,
plus any runtime exceptions/timeouts. Complements the static symbol gate.

Usage:
  behavior_report.py <corpus dir> [--out report.txt] [--json]
  behavior_report.py check --baseline b.json.gz <corpus dir>
"""
import argparse
import collections
import glob
import gzip
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gap_scan as gs

BASELINE = os.path.join(os.path.dirname(HERE), "abi", "behavior_baseline.json.gz") if False else os.path.join(HERE, "..", "..", "tests", "abi", "behavior_baseline.json.gz")


# Framework methods whose empty/return-default body is a design extension point
# (overridable callbacks or simple state setters) rather than missing behavior.
HOOK_PREFIXES = ("onViewAdded", "onViewRemoved", "onVisibilityChanged", "onFinishInflate",
                 "onLayout(", "onSizeChanged", "drawableStateChanged", "onAttachedToWindow",
                 "onDetachedFromWindow", "onWindowVisibilityChanged", "onScrollChanged",
                 "onCreateDrawableState", "saveAttributeDataForStyleable", "onActivityPre",
                 "onActivityPost", "setAllCaps", "setIncludeFontPadding", "recycle",
                 "Trace;.beginSection", "Trace;.endSection", "Trace;.isEnabled",
                 "onCreate(", "onStart", "onResume", "onPause", "onStop", "onDestroy",
                 "onActivityCreated", "onAttach", "onDetach", "onViewCreated",
                 "onWindowFocusChanged", "onConfigurationChanged", "requestApplyInsets",
                 "invalidateOutline", "onSaveInstanceState", "onRestoreInstanceState", "onTextChanged",
                 "onRequestPermissionsResult",
                 # AsyncTask overridable callbacks (base impls are empty on Android)
                 "onPreExecute", "doInBackground", "onProgressUpdate", "onPostExecute",
                 "onCancelled", "handleMessage",
                 # Binder / callbacks overridable by apps
                 "onTransact", "onCallbackDied", "onReceiveResult",
                 # Parcelable contract: Bundle.describeContents() legitimately returns 0
                 "describeContents",
                 # Drawable / Shape / Drawable.Callback overridable extension points
                 # (base impls are intentionally empty/no-op on Android)
                 "draw(", "getOutline(", "inflate(", "isStateful(", "jumpToCurrentState(",
                 "onBoundsChange(", "onLevelChange(", "onStateChange(", "onResize(",
                 "hasAlpha(", "invalidateDrawable(", "scheduleDrawable(", "unscheduleDrawable(",
                 # View / ViewGroup / Accessibility / Animation overridable callbacks
                 "computeScroll(", "onCheckIsTextEditor(", "onInitializeAccessibilityEvent(",
                 "onInitializeAccessibilityNodeInfo(", "onPopulateAccessibilityEvent(",
                 "onProvideStructure(", "onProvideAutofillStructure(", "onCreateView(",
                 "applyTransformation(", "onControllableInsetsChanged(",
                 "onReady(", "onFinished(", "onCancelled(",
                 "onAccessibilityStateChanged(", "onTouchExplorationStateChanged(",
                 "onSurfaceTextureAvailable(", "onSurfaceTextureSizeChanged(",
                 "onSurfaceTextureUpdated(", "onSurfaceTextureDestroyed(",
                 "surfaceCreated(", "surfaceChanged(", "surfaceDestroyed(",
                 # GestureDetector / ActionMode callback interfaces
                 "onDown(", "onFling(", "onScroll(", "onLongPress(", "onShowPress(",
                 "onSingleTapUp(", "onDoubleTap(", "onDoubleTapEvent(", "onSingleTapConfirmed(",
                 "onCreateActionMode(", "onPrepareActionMode(", "onActionItemClicked(",
                 "onGetContentRect(", "onDestroyActionMode(",
                 # Kotlin interface DefaultImpls forwarders for the callbacks above
                 "DefaultImpls;.", "lockCanvas(", "lockHardwareCanvas(", "unlockCanvasAndPost(",
                 "isCreating(", "removeCallback(",
                 # ContentProvider overridable CRUD defaults (base returns null/0)
                 "delete(", "getType(", "insert(", "query(", "update(",
                 # ComponentCallbacks / PackageInstaller.SessionCallback hooks
                 "onLowMemory(", "onTrimMemory(", "onActiveChanged(", "onBadgingChanged(",
                 "onCreated(", "onProgressChanged(",
                 # App-level overridable callbacks (base impls are no-ops on Android)
                 "onFragment", "onActivityDestroyed(", "onActivityPaused(", "onActivityResumed(",
                 "onActivitySaveInstanceState(", "onActivityStarted(", "onActivityStopped(",
                 "onTouchEvent(", "setApplicationContext(", "onHandleIntent(", "onBind(",
                 "onSharedElementsReady(",
                 # Widget overridable callbacks / base adapter defaults
                 "getGroupCount(", "getChildrenCount(", "getGroup(", "getChild(",
                 "hasStableIds(", "bindView(", "newView(", "onSelectionChanged(",
                 "setIsIndicator(", "onScrollStateChanged(",
                 # Text style / direction heuristic overridable callbacks
                 "updateDrawState(", "updateMeasureState(", "isRtl(",
                 # Database overridable callbacks
                 "deliverSelfNotifications(", "onAllReferencesReleased(",
                 "onConfigure(", "onOpen(", "onUpgrade(", "onDowngrade(",
                 "onCreate(", "onCorruption(",
                 # Animator listener adapter callbacks
                 "onAnimationCancel(", "onAnimationEnd(", "onAnimationRepeat(",
                 "onAnimationStart(",
                 # ConnectivityManager.NetworkCallback overridable callbacks
                 "onAvailable(", "onLost(", "onCapabilitiesChanged(", "onLinkPropertiesChanged(",
                 "onUnavailable(", "onBlockedStatusChanged(",
                 # LruCache overridable callbacks
                 "create(", "entryRemoved(", "sizeOf(",
                 # Transition listener callbacks
                 "onTransitionStart(", "onTransitionEnd(", "onTransitionCancel(",
                 "onTransitionPause(", "onTransitionResume(",
                 # MediaSession.Callback overridable callbacks
                 "onCommand(", "onCustomAction(", "onFastForward(", "onMediaButtonEvent(",
                 "onPause(", "onPlay(", "onPlayFromMediaId(", "onPlayFromSearch(", "onPlayFromUri(",
                 "onPrepare(", "onPrepareFromMediaId(", "onPrepareFromSearch(", "onPrepareFromUri(",
                 "onRewind(", "onSeekTo(", "onSetPlaybackSpeed(", "onSetRating(",
                 "onSkipToNext(", "onSkipToPrevious(", "onStop(",
                 # MediaBrowserService overridable callbacks
                 "onGetRoot(", "onLoadChildren(", "onLoadItem(",
                 # FingerprintManager.AuthenticationCallback overridable callbacks
                 "onAuthenticationError(", "onAuthenticationFailed(", "onAuthenticationHelp(",
                 "onAuthenticationSucceeded(",
                 # Transition subclass overridable callbacks (capture/animator hooks)
                 "captureStartValues(", "captureEndValues(", "onAppear(", "onDisappear(",
                 "createAnimator(",
                 # Location GNSS callbacks / listeners
                 "onGnssMeasurementsReceived(", "onStatusChanged(", "onFirstFix(",
                 "onSatelliteStatusChanged(", "onGpsStatusChanged(", "onStarted(", "onStopped(",
                 # AccountManager listener callback
                 "onAccountsUpdated(",
                 # OnAccountsUpdateListener / LocationListener callbacks
                 "onLocationChanged(",
                 # WebViewClient / WebChromeClient / DownloadListener overridable callbacks
                 "doUpdateVisitedHistory(", "onLoadResource(", "onPageFinished(", "onPageStarted(",
                 "onReceivedError(", "onReceivedHttpAuthRequest(", "onReceivedHttpError(",
                 "onReceivedSslError(", "onScaleChanged(", "onTooManyRedirects(",
                 "shouldInterceptRequest(", "shouldOverrideKeyEvent(", "shouldOverrideUrlLoading(",
                 "onCloseWindow(", "onConsoleMessage(", "onCreateWindow(",
                 "onGeolocationPermissionsShowPrompt(", "onJsAlert(", "onJsConfirm(", "onJsPrompt(",
                 "onPermissionRequest(", "onReceivedIcon(", "onReceivedTitle(", "onRequestFocus(",
                 "onShowFileChooser(", "onDownloadStart(", "onOverScrolled(",
                 "onCreateContextMenu(")


def is_hook(key):
    # Kotlin interface default-method holders ($DefaultImpls) are compiler
    # generated forwarders/no-op defaults, not framework behavior.
    if "$DefaultImpls;" in key:
        return True
    # android.util.Property base get/set/isReadOnly are overridable hooks
    # (subclasses override them; the base exists so Property.of() can be
    # subclassed without anonymous-object boilerplate).
    if key.startswith("Landroid/util/Property;."):
        return True
    rest = key.split(";.", 1)[-1]
    return any(rest.startswith(p) for p in HOOK_PREFIXES)


def framework_coverage():
    """Per-package implementation coverage of android.* methods in boot.dex."""
    boot_path = os.path.join(HERE, "..", "..", "tests", "phase0", "out", "boot.dex")
    boot = gs.parse_dex_method_bodies(open(boot_path, "rb").read())
    overlay_path = os.path.join(os.path.dirname(boot_path), "overlay.dex")
    overlay = {}
    if os.path.isfile(overlay_path):
        overlay = gs.parse_dex_method_bodies(open(overlay_path, "rb").read())
    pkgs = collections.defaultdict(lambda: [0, 0, 0])
    for k, v in boot.items():
        if not k.startswith("Landroid/"):
            continue
        parts = k[1:].split("/")
        pkg = "/".join(parts[:2]) if len(parts) > 2 else parts[0]
        if v == "real":
            pkgs[pkg][0] += 1
        elif v == "shallow":
            pkgs[pkg][1] += 1
    for k, v in overlay.items():
        if not k.startswith("Landroid/"):
            continue
        parts = k[1:].split("/")
        pkg = "/".join(parts[:2]) if len(parts) > 2 else parts[0]
        if v == "shallow":
            pkgs[pkg][2] += 1
    out = {}
    for pkg, (real, shallow, ov) in pkgs.items():
        total = real + shallow
        out[pkg] = {"real": real, "shallow": shallow, "overlay_shallow": ov,
                    "pct": round(100.0 * real / total, 1) if total else 0.0}
    return out


def scan_corpus(corpus):
    per = {}
    total_shallow = collections.Counter()
    total_stub = collections.Counter()
    for apk in sorted(glob.glob(os.path.join(corpus, "*.apk"))):
        g = gs.run_apk_gap(apk)
        name = os.path.basename(apk)
        sh = g.get("shallow", {})
        st = g.get("methods", {})
        for k, v in sh.items():
            total_shallow[k] += v
        for k, v in st.items():
            total_stub[k] += v
        per[name] = {"shallow_methods": len(sh), "stub_methods": len(st),
                     "shallow": sh, "stub": st}
    return per, total_shallow, total_stub


def cmd_baseline(args):
    per, sh, st = scan_corpus(args.corpus)
    data = {"corpus": os.path.basename(args.corpus.rstrip("/")), "per_apk": per,
            "shallow": dict(sh), "stub": dict(st)}
    if args.out.endswith(".gz"):
        with gzip.open(args.out, "wt") as f:
            json.dump(data, f, separators=(",", ":"), sort_keys=True)
    else:
        json.dump(data, open(args.out, "w"), indent=1, sort_keys=True)
    print("BEHAVIOR_BASELINE_WRITTEN apks=%d shallow=%d stub=%d -> %s" % (len(per), len(sh), len(st), args.out))
    return 0


def cmd_check(args):
    if not os.path.isfile(args.baseline):
        print("BEHAVIOR_BASELINE_MISSING")
        return 1
    with gzip.open(args.baseline, "rt") as f:
        base = json.load(f)
    _, sh, st = scan_corpus(args.corpus)
    base_sh = set(base.get("shallow", {}).keys())
    base_st = set(base.get("stub", {}).keys())
    new_sh = sorted(k for k in sh if k not in base_sh)
    new_st = sorted(k for k in st if k not in base_st)
    print("behavior shallow: current=%d baseline=%d new=%d" % (len(sh), len(base_sh), len(new_sh)))
    print("behavior stub: current=%d baseline=%d new=%d" % (len(st), len(base_st), len(new_st)))
    for k in new_sh[:40]:
        print("NEW SHALLOW %s x%d" % (k, sh[k]))
    for k in new_st[:40]:
        print("NEW STUB %s x%d" % (k, st[k]))
    if new_sh or new_st:
        print("BEHAVIOR_GATE_FAIL")
        return 1
    print("BEHAVIOR_GATE_PASS")
    return 0


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("report")
    r.add_argument("corpus")
    r.add_argument("--out", default="")
    r.add_argument("--json", action="store_true")
    r.add_argument("--top", type=int, default=40)
    b = sub.add_parser("baseline")
    b.add_argument("corpus")
    b.add_argument("-o", "--out", default=os.path.join(HERE, "..", "..", "tests", "abi", "behavior_baseline.json.gz"))
    b.set_defaults(func=lambda a: cmd_baseline(a))
    c = sub.add_parser("check")
    c.add_argument("corpus")
    c.add_argument("--baseline", default=os.path.join(HERE, "..", "..", "tests", "abi", "behavior_baseline.json.gz"))
    c.set_defaults(func=lambda a: cmd_check(a))
    args = ap.parse_args()
    if args.cmd == "report":
        per, sh, st = scan_corpus(args.corpus)
        if args.json:
            print(json.dumps({"per_apk": per, "shallow": dict(sh), "stub": dict(st)}, indent=1, sort_keys=True))
            return
        lines = []
        lines.append("corpus=%s apks=%d shallow_methods=%d stub_methods=%d" % (args.corpus, len(per), len(sh), len(st)))
        hooks = {k: v for k, v in sh.items() if is_hook(k)}
        real = {k: v for k, v in sh.items() if not is_hook(k)}
        lines.append("-- shallow split: hooks=%d methods/%d calls  data=%d methods/%d calls" % (
            len(hooks), sum(hooks.values()), len(real), sum(real.values())))
        lines.append("-- top shallow android.* calls (data-returning / non-hook first):")
        for k, n in sorted(real.items(), key=lambda kv: -kv[1])[:args.top]:
            lines.append("%8d %s" % (n, k))
        lines.append("-- top shallow hook methods:")
        for k, n in sorted(hooks.items(), key=lambda kv: -kv[1])[:args.top]:
            lines.append("%8d %s" % (n, k))
        cov = framework_coverage()
        tot_real = sum(v["real"] for v in cov.values())
        tot_shallow = sum(v["shallow"] for v in cov.values())
        tot_ov = sum(v["overlay_shallow"] for v in cov.values())
        lines.append("-- framework implementation coverage (android.* boot methods): "
                     "real=%d shallow=%d pct=%.1f%% overlay_shallow=%d" % (
                         tot_real, tot_shallow,
                         100.0 * tot_real / max(1, tot_real + tot_shallow), tot_ov))
        for pkg in sorted(cov, key=lambda k: -cov[k]["real"]):
            v = cov[pkg]
            lines.append("COVERAGE %-24s real=%4d shallow=%4d pct=%5.1f%% overlay=%5d" % (
                pkg, v["real"], v["shallow"], v["pct"], v["overlay_shallow"]))
        lines.append("-- per APK:")
        for name in sorted(per):
            e = per[name]
            lines.append("%3d shallow %3d stub  %s" % (e["shallow_methods"], e["stub_methods"], name))
        out = "\n".join(lines) + "\n"
        if args.out:
            open(args.out, "w").write(out)
            print("BEHAVIOR_REPORT_WRITTEN -> %s" % args.out)
        else:
            print(out)
        return
    if args.cmd == "baseline":
        per, sh, st = scan_corpus(args.corpus)
        data = {"corpus": os.path.basename(args.corpus.rstrip("/")), "per_apk": per,
                "shallow": dict(sh), "stub": dict(st)}
        if args.out.endswith(".gz"):
            with gzip.open(args.out, "wt") as f:
                json.dump(data, f, separators=(",", ":"), sort_keys=True)
        else:
            json.dump(data, open(args.out, "w"), indent=1, sort_keys=True)
        print("BEHAVIOR_BASELINE_WRITTEN apks=%d shallow=%d stub=%d -> %s" % (len(per), len(sh), len(st), args.out))
        return
    if args.cmd == "check":
        if not os.path.isfile(args.baseline):
            print("BEHAVIOR_BASELINE_MISSING")
            return 1
        with gzip.open(args.baseline, "rt") as f:
            base = json.load(f)
        _, sh, st = scan_corpus(args.corpus)
        base_sh = set(base.get("shallow", {}).keys())
        base_st = set(base.get("stub", {}).keys())
        new_sh = sorted(k for k in sh if k not in base_sh)
        new_st = sorted(k for k in st if k not in base_st)
        print("behavior shallow: current=%d baseline=%d new=%d" % (len(sh), len(base_sh), len(new_sh)))
        print("behavior stub: current=%d baseline=%d new=%d" % (len(st), len(base_st), len(new_st)))
        for k in new_sh[:40]:
            print("NEW SHALLOW %s x%d" % (k, sh[k]))
        for k in new_st[:40]:
            print("NEW STUB %s x%d" % (k, st[k]))
        if new_sh or new_st:
            print("BEHAVIOR_GATE_FAIL")
            return 1
        print("BEHAVIOR_GATE_PASS")
        return 0


if __name__ == "__main__":
    main()
