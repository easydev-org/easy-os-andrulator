// ABI client: android.transition real state through the public SDK surface
// (Transition duration/startDelay/interpolator/targets/listeners/pathMotion,
// TransitionSet children/ordering/duration propagation, TransitionManager
// scene transitions + delayed transition bookkeeping, Scene enter/exit).
fun main() {
    val ctx = android.app.Application()
    val v = android.view.View(ctx)
    val t = android.transition.Fade()
    t.setDuration(200L)
    t.setStartDelay(50L)
    val interp = android.view.animation.LinearInterpolator()
    t.setInterpolator(interp)
    t.addTarget(42)
    t.addTarget(v)
    var started = 0
    val listener = object : android.transition.Transition.TransitionListener {
        override fun onTransitionStart(transition: android.transition.Transition?) { started++ }
        override fun onTransitionEnd(transition: android.transition.Transition?) { }
        override fun onTransitionCancel(transition: android.transition.Transition?) { }
        override fun onTransitionPause(transition: android.transition.Transition?) { }
        override fun onTransitionResume(transition: android.transition.Transition?) { }
    }
    t.addListener(listener)
    t.removeTarget(42); t.removeListener(listener)
    val pathMotion = object : android.transition.PathMotion() {
        override fun getPath(startX: Float, startY: Float, endX: Float, endY: Float): android.graphics.Path = android.graphics.Path()
    }
    t.setPathMotion(pathMotion)
    println("t=" + t.getDuration() + "," + t.getStartDelay() + "," + (t.getInterpolator() === interp) + " path=" + (t.getPathMotion() === pathMotion))

    // TransitionSet
    val set = android.transition.TransitionSet()
    val a = android.transition.Fade()
    val b = android.transition.Slide(3)
    set.addTransition(a); set.addTransition(b)
    set.setDuration(150L); set.setOrdering(android.transition.TransitionSet.ORDERING_SEQUENTIAL)
    println("set.count=" + set.getTransitionCount() + " " + (set.getTransitionAt(0) === a) + " dur=" + a.getDuration() + " ordering=" + set.getOrdering() + " edge=" + b.getSlideEdge())
    set.removeTransition(a)
    println("set.afterRemove=" + set.getTransitionCount())

    // Scene + TransitionManager
    val root = android.widget.FrameLayout(ctx)
    val sceneA = android.transition.Scene(root)
    val sceneB = android.transition.Scene(root, v)
    var enters = 0; var exits = 0
    sceneA.setEnterAction(object : Runnable { override fun run() { enters++ } })
    sceneA.setExitAction(object : Runnable { override fun run() { exits++ } })
    sceneA.enter(); sceneA.exit()
    val tm = android.transition.TransitionManager()
    tm.setTransition(sceneA, sceneB, t)
    tm.transitionTo(sceneB)
    println("scene=" + enters + "," + exits + " current=" + (android.transition.Scene.getCurrentScene(root) === sceneB))

    // Delayed transitions
    android.transition.TransitionManager.beginDelayedTransition(root, t)
    android.transition.TransitionManager.endTransitions(root)
    println("tm.delayed=ok")

    // ChangeBounds
    val cb = android.transition.ChangeBounds()
    cb.setResizeClip(true)
    println("changeBounds=" + cb.getResizeClip() + " props=" + cb.getTransitionProperties().size)

    println("END")
}
