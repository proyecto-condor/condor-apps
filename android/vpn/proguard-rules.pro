# JNA and the generated bindings are reached by reflection.
-keep class com.sun.jna.** { *; }
-keep class org.proyectocondor.core.** { *; }
-dontwarn java.awt.**
