plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// 被填充的一方。同一份登录页装成三个包：普通 App、白名单里的实验浏览器、不在白名单里的 App。
android {
    namespace = "dev.keex.k007.client"
    compileSdk = 35
    buildToolsVersion = "35.0.1"
    defaultConfig {
        minSdk = 28
        targetSdk = 35
        versionCode = 1
        versionName = "0"
    }
    flavorDimensions += "role"
    productFlavors {
        create("app") { applicationId = "dev.keex.k007.client" }
        create("browser") { applicationId = "dev.keex.k007.browser" }
        create("evil") { applicationId = "dev.keex.k007.evil" }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions.jvmTarget = "17"
}

dependencies {
    implementation("androidx.credentials:credentials:1.3.0")
}
