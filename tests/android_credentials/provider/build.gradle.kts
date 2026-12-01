plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "dev.keex.k007"
    compileSdk = 35
    buildToolsVersion = "35.0.1"
    defaultConfig {
        applicationId = "dev.keex.k007"
        minSdk = 28
        targetSdk = 35
        versionCode = 1
        versionName = "0"
        // 可信浏览器白名单：包名:签名证书 SHA-256，逗号分隔。build.py 传入实验浏览器和本机 debug 证书。
        buildConfigField("String", "TRUSTED_BROWSERS", "\"${providers.gradleProperty("keexTrustedBrowsers").get()}\"")
    }
    buildFeatures.buildConfig = true
    // JNI 壳和 K004 共用同一个文件；那里的联网探针不进这个包。
    sourceSets["main"].kotlin.srcDir("../../mobile/android-overlay/kotlin")
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions.jvmTarget = "17"
}

tasks.withType<org.jetbrains.kotlin.gradle.tasks.KotlinCompile>().configureEach {
    exclude("**/ProbeActivity.kt")
}

dependencies {
    implementation("androidx.credentials:credentials:1.3.0")
}

for (name in listOf("WebCaller", "FillTarget", "UnlockAttempt")) {
    tasks.register<JavaExec>("test$name") {
        dependsOn("compileDebugUnitTestKotlin")
        classpath = files(
            layout.buildDirectory.dir("tmp/kotlin-classes/debugUnitTest"),
            layout.buildDirectory.dir("tmp/kotlin-classes/debug"),
            layout.buildDirectory.dir("intermediates/javac/debug/compileDebugJavaWithJavac/classes"),
            configurations.named("debugUnitTestRuntimeClasspath"),
        )
        mainClass.set("dev.keex.k007.${name}Test")
    }
}
