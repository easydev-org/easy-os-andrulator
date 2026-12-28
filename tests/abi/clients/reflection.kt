// ABI client: java.lang.Class reflection over Android framework types
// (fields/methods/constructors, modifiers, isAssignableFrom/isInstance,
// Method.invoke, Field.get/set, Constructor.newInstance, boxing).
fun main() {
    val vc = Class.forName("android.view.View")
    println("View.name=" + vc.name)
    println("View.simple=" + vc.simpleName)
    println("View.isPublic=" + java.lang.reflect.Modifier.isPublic(vc.modifiers))
    println("View.isInterface=" + vc.isInterface)
    println("View.isEnum=" + vc.isEnum)
    println("View.isAssignableFrom(View)=" + vc.isAssignableFrom(vc))
    println("View.isAssignableFrom(TextView)=" + vc.isAssignableFrom(Class.forName("android.widget.TextView")))
    println("TextView.isAssignableFrom(View)=" + Class.forName("android.widget.TextView").isAssignableFrom(vc))
    println("Bundle.isAssignableFrom(Intent)=" + android.os.Bundle::class.java.isAssignableFrom(android.content.Intent::class.java))

    val f = vc.getField("VISIBLE")
    println("field.name=" + f.name)
    println("field.type=" + f.type.name)
    println("field.declaring=" + f.declaringClass.name)
    println("field.static=" + java.lang.reflect.Modifier.isStatic(f.modifiers))
    println("field.final=" + java.lang.reflect.Modifier.isFinal(f.modifiers))
    println("field.public=" + java.lang.reflect.Modifier.isPublic(f.modifiers))
    println("field.get=" + f.get(null))
    println("field.getInt=" + f.getInt(null))

    val nofield = try { vc.getField("DOES_NOT_EXIST_XYZ"); "found" } catch (e: NoSuchFieldException) { "NoSuchFieldException" }
    println("missingField=" + nofield)

    val m = vc.getMethod("getVisibility", *arrayOf<Class<*>>())
    println("method.name=" + m.name)
    println("method.declaring=" + m.declaringClass.name)
    println("method.returnType=" + m.returnType.name)
    println("method.paramCount=" + m.parameterTypes.size)
    println("method.public=" + java.lang.reflect.Modifier.isPublic(m.modifiers))

    val m2 = vc.getMethod("setVisibility", Integer.TYPE)
    println("setVisibility.params=" + m2.parameterTypes.map { it.name })
    println("setVisibility.return=" + m2.returnType.name)

    // Invoke real methods via reflection on a concrete framework instance
    // (Bundle.putString/getString; Rect.set/getWidth).
    val b0 = android.os.Bundle()
    val put = Class.forName("android.os.Bundle").getMethod("putString", String::class.java, String::class.java)
    put.invoke(b0, "k0", "v0")
    val get = Class.forName("android.os.Bundle").getMethod("getString", String::class.java)
    println("invoke.bundle=" + get.invoke(b0, "k0"))
    val r = android.graphics.Rect(1, 2, 3, 4)
    println("rect.width=" + r.width())
    val set = Class.forName("android.graphics.Rect").getMethod("set", Integer.TYPE, Integer.TYPE, Integer.TYPE, Integer.TYPE)
    set.invoke(r, 10, 20, 30, 40)
    println("rect.after=" + r.left + "," + r.top + "," + r.right + "," + r.bottom)

    // Interface / abstract modifiers
    println("Runnable.isIface=" + java.lang.Runnable::class.java.isInterface)
    println("ViewGroup.abstract=" + java.lang.reflect.Modifier.isAbstract(Class.forName("android.view.ViewGroup").modifiers))
    println("TextView.final=" + java.lang.reflect.Modifier.isFinal(Class.forName("android.widget.TextView").modifiers))

    // Class.isInstance
    val b1 = android.os.Bundle()
    println("isInstance.bundle.as.Object=" + Class.forName("java.lang.Object").isInstance(b1))
    println("isInstance.bundle.as.String=" + Class.forName("java.lang.String").isInstance(b1))
    println("isInstance.null=" + vc.isInstance(null))

    // Constructor.newInstance on a simple framework type
    val bc = Class.forName("android.os.Bundle")
    val ctor = bc.getConstructor()
    val b = ctor.newInstance() as android.os.Bundle
    b.putString("k", "v")
    println("bundle.k=" + b.getString("k"))

    // getDeclaredMethod on own class & getDeclaredFields
    val im = vc.getDeclaredMethod("getVisibility", *arrayOf<Class<*>>())
    println("declared.getVisibility=" + im.name)
    val df = Class.forName("android.content.Intent").declaredFields.map { it.name }.contains("extras")
    // extras may be Kotlin-private field; at least declaredFields is non-empty
    println("Intent.declaredFields>0=" + (Class.forName("android.content.Intent").declaredFields.size > 0))
    println("END")
}
