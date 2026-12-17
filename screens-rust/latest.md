# screens-rust: failure

- commit: a36ca7f4ec97cdb825d184426a1af39718c1a7a3
- ref: rust
- run: https://github.com/plentysoftware/plenty-refuel/actions/runs/50003518072
- time: 2026-12-17T07:48:04Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
A problem occurred configuring root project 'plenty-refuel'.
> Could not resolve all artifacts for configuration 'classpath'.
   > Could not find org.jetbrains.kotlin:kotlin-stdlib:2.4.10.
     Searched in the following locations:
```
## End of the log
```
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/google/protobuf/protobuf-java-util/3.25.5/protobuf-java-util-3.25.5.pom
       - https://repo.maven.apache.org/maven2/com/google/protobuf/protobuf-java-util/3.25.5/protobuf-java-util-3.25.5.pom
       - https://plugins.gradle.org/m2/com/google/protobuf/protobuf-java-util/3.25.5/protobuf-java-util-3.25.5.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:bundletool:1.18.3
   > Could not find com.google.dagger:dagger:2.28.3.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/google/dagger/dagger/2.28.3/dagger-2.28.3.pom
       - https://repo.maven.apache.org/maven2/com/google/dagger/dagger/2.28.3/dagger-2.28.3.pom
       - https://plugins.gradle.org/m2/com/google/dagger/dagger/2.28.3/dagger-2.28.3.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:bundletool:1.18.3
   > Could not find org.bitbucket.b_c:jose4j:0.9.5.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/bitbucket/b_c/jose4j/0.9.5/jose4j-0.9.5.pom
       - https://repo.maven.apache.org/maven2/org/bitbucket/b_c/jose4j/0.9.5/jose4j-0.9.5.pom
       - https://plugins.gradle.org/m2/org/bitbucket/b_c/jose4j/0.9.5/jose4j-0.9.5.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:bundletool:1.18.3
   > Could not find org.slf4j:slf4j-api:1.7.30.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/slf4j/slf4j-api/1.7.30/slf4j-api-1.7.30.pom
       - https://repo.maven.apache.org/maven2/org/slf4j/slf4j-api/1.7.30/slf4j-api-1.7.30.pom
       - https://plugins.gradle.org/m2/org/slf4j/slf4j-api/1.7.30/slf4j-api-1.7.30.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:bundletool:1.18.3
   > Could not find com.google.guava:guava:33.4.0-jre.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/google/guava/guava/33.4.0-jre/guava-33.4.0-jre.pom
       - https://repo.maven.apache.org/maven2/com/google/guava/guava/33.4.0-jre/guava-33.4.0-jre.pom
       - https://plugins.gradle.org/m2/com/google/guava/guava/33.4.0-jre/guava-33.4.0-jre.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.analytics-library:crash:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:builder:9.5.1 > com.android.tools.analytics-library:tracker:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.analytics-library:shared:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.lint:lint-typedef-remover:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > androidx.databinding:databinding-compiler-common:9.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools:sdklib:32.5.1 > com.android.tools:common:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:builder:9.5.1 > com.android.tools.build:apkzlib:9.5.1
   > Could not find org.apache.httpcomponents:httpclient:4.5.14.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/apache/httpcomponents/httpclient/4.5.14/httpclient-4.5.14.pom
       - https://repo.maven.apache.org/maven2/org/apache/httpcomponents/httpclient/4.5.14/httpclient-4.5.14.pom
       - https://plugins.gradle.org/m2/org/apache/httpcomponents/httpclient/4.5.14/httpclient-4.5.14.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.analytics-library:crash:32.5.1
   > Could not find net.java.dev.jna:jna-platform:5.6.0.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/net/java/dev/jna/jna-platform/5.6.0/jna-platform-5.6.0.pom
       - https://repo.maven.apache.org/maven2/net/java/dev/jna/jna-platform/5.6.0/jna-platform-5.6.0.pom
       - https://plugins.gradle.org/m2/net/java/dev/jna/jna-platform/5.6.0/jna-platform-5.6.0.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.analytics-library:shared:32.5.1
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools:sdklib:32.5.1 > com.android.tools:common:32.5.1
   > Could not find com.googlecode.juniversalchardet:juniversalchardet:1.0.3.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/googlecode/juniversalchardet/juniversalchardet/1.0.3/juniversalchardet-1.0.3.pom
       - https://repo.maven.apache.org/maven2/com/googlecode/juniversalchardet/juniversalchardet/1.0.3/juniversalchardet-1.0.3.pom
       - https://plugins.gradle.org/m2/com/googlecode/juniversalchardet/juniversalchardet/1.0.3/juniversalchardet-1.0.3.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > androidx.databinding:databinding-compiler-common:9.5.1
   > Could not find org.ow2.asm:asm:9.9.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/ow2/asm/asm/9.9/asm-9.9.pom
       - https://repo.maven.apache.org/maven2/org/ow2/asm/asm/9.9/asm-9.9.pom
       - https://plugins.gradle.org/m2/org/ow2/asm/asm/9.9/asm-9.9.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-processor:1.0.0-beta10
   > Could not find org.ow2.asm:asm-util:9.9.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/ow2/asm/asm-util/9.9/asm-util-9.9.pom
       - https://repo.maven.apache.org/maven2/org/ow2/asm/asm-util/9.9/asm-util-9.9.pom
       - https://plugins.gradle.org/m2/org/ow2/asm/asm-util/9.9/asm-util-9.9.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-processor:1.0.0-beta10
   > Could not find org.ow2.asm:asm-commons:9.9.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/ow2/asm/asm-commons/9.9/asm-commons-9.9.pom
       - https://repo.maven.apache.org/maven2/org/ow2/asm/asm-commons/9.9/asm-commons-9.9.pom
       - https://plugins.gradle.org/m2/org/ow2/asm/asm-commons/9.9/asm-commons-9.9.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-processor:1.0.0-beta10
   > Could not find org.jdom:jdom2:2.0.6.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/jdom/jdom2/2.0.6/jdom2-2.0.6.pom
       - https://repo.maven.apache.org/maven2/org/jdom/jdom2/2.0.6/jdom2-2.0.6.pom
       - https://plugins.gradle.org/m2/org/jdom/jdom2/2.0.6/jdom2-2.0.6.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-processor:1.0.0-beta10
   > Could not find org.jetbrains.kotlin:kotlin-stdlib:2.4.10.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/org/jetbrains/kotlin/kotlin-stdlib/2.4.10/kotlin-stdlib-2.4.10.pom
       - https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-stdlib/2.4.10/kotlin-stdlib-2.4.10.pom
       - https://plugins.gradle.org/m2/org/jetbrains/kotlin/kotlin-stdlib/2.4.10/kotlin-stdlib-2.4.10.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-processor:1.0.0-beta10
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-core:1.0.0-beta10
   > Could not find com.google.code.gson:gson:2.11.0.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/google/code/gson/gson/2.11.0/gson-2.11.0.pom
       - https://repo.maven.apache.org/maven2/com/google/code/gson/gson/2.11.0/gson-2.11.0.pom
       - https://plugins.gradle.org/m2/com/google/code/gson/gson/2.11.0/gson-2.11.0.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build.jetifier:jetifier-core:1.0.0-beta10
   > Could not find com.google.code.findbugs:jsr305:3.0.2.
     Searched in the following locations:
       - https://dl.google.com/dl/android/maven2/com/google/code/findbugs/jsr305/3.0.2/jsr305-3.0.2.pom
       - https://repo.maven.apache.org/maven2/com/google/code/findbugs/jsr305/3.0.2/jsr305-3.0.2.pom
       - https://plugins.gradle.org/m2/com/google/code/findbugs/jsr305/3.0.2/jsr305-3.0.2.pom
     Required by:
         buildscript of root project 'plenty-refuel' > com.android.application:com.android.application.gradle.plugin:9.5.1 > com.android.tools.build:gradle:9.5.1 > com.android.tools.build:builder:9.5.1 > com.android.tools.build:apkzlib:9.5.1

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 17s
```
