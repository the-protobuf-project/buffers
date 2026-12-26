#!/bin/sh
# Checks generated Kotlin (and the Java capnpc-java writes) against the real
# runtime libraries. Usage: sh kotlin.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# A GENERATED_DIR whose name ends in -kmp is the flatbuffers kotlin-kmp output.
# TOOLS_DIR holds kotlinc/kotlinc/bin/kotlinc, flatbuffers-src/flatbuffers-*/,
# libthrift/libthrift-*.jar, slf4j/slf4j-api-*.jar,
# coroutines/kotlinx-coroutines-core-jvm-*.jar and capnp-runtime/runtime-*.jar.
# Prints one line: VALUE<TAB>COMMAND OR REASON. Downloads nothing.
here=$(cd "$(dirname "$0")" && pwd)
target=$1 gen=$2 tools=$3 work=$4
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: kotlin.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
case $target in
  ros | wire) say "not run" "schema only: the consuming build runs the code generator" ;;
esac
[ -d "$gen" ] || say "not run" "no generated directory"
command -v java >/dev/null 2>&1 || say "not run" "java is not installed"
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd) tools=$(cd "$tools" 2>/dev/null && pwd) || say "not run" "TOOLS_DIR does not exist"
log=$work/kotlin-$target.log
: >"$log"
export JAVA_OPTS="-Djava.io.tmpdir=$work"
kotlinc=$tools/kotlinc/kotlinc/bin/kotlinc

# first FILE_GLOB: the first existing path of a glob, or empty.
first() { for p in $1; do [ -e "$p" ] && { printf %s "$p"; return; }; done; }

# fail_line: the first error line of the log, without the generated path.
fail_line() { grep -m1 -e 'error' "$log" | sed "s#$gen/##" | cut -c1-200; }

# need PATH WHAT: stops with "not run" when PATH is empty or missing.
need() { [ -n "$1" ] && [ -e "$1" ] || say "not run" "$2 is not in TOOLS_DIR"; }

# sources EXT: the generated files with that extension, one per line.
sources() { find "$gen" -type f -name "*.$1" | sort; }

# fb_java: builds the Java runtime of the matching flatbuffers source into $work/fbjava.
fb_java() {
  fbsrc=$(first "$tools/flatbuffers-src/flatbuffers-*")
  need "$fbsrc" "the flatbuffers source archive"
  rm -rf "$work/fbjava" && mkdir -p "$work/fbjava"
  # shellcheck disable=SC2046
  javac -nowarn -d "$work/fbjava" $(find "$fbsrc/java/src/main/java" -name '*.java') >>"$log" 2>&1 \
    || say "not run" "the flatbuffers Java runtime did not build: $(fail_line)"
}

case $target in
  flatbuffers)
    need "$kotlinc" "kotlinc"
    case $gen in
      *-kmp)
        fbsrc=$(first "$tools/flatbuffers-src/flatbuffers-*")
        need "$fbsrc" "the flatbuffers source archive"
        ks=$fbsrc/kotlin/flatbuffers-kotlin/src
        rm -rf "$work/kmplib" "$work/kmpout" && mkdir -p "$work/kmplib" "$work/kmpout"
        # The library is a Gradle multiplatform project; common and jvm fragments build its JVM half.
        "$kotlinc" -nowarn -Xmulti-platform -opt-in=kotlin.ExperimentalUnsignedTypes \
          -Xfragments=common,jvm -Xfragment-refines=jvm:common \
          -Xfragment-sources=common:"$ks/commonMain" -Xfragment-sources=jvm:"$ks/jvmMain" \
          -d "$work/kmplib" "$ks/commonMain" "$ks/jvmMain" >>"$log" 2>&1 \
          || say "not run" "the flatbuffers-kotlin runtime did not build: $(fail_line)"
        cmd="kotlinc -cp flatbuffers-kotlin(built from source) over every generated .kt"
        # shellcheck disable=SC2046
        "$kotlinc" -nowarn -opt-in=kotlin.ExperimentalUnsignedTypes -cp "$work/kmplib" -d "$work/kmpout" \
          $(sources kt) >>"$log" 2>&1 \
          || say "fails" "$cmd: $(fail_line) ($(find "$gen" -name '*.kt' -size -200c | wc -l | tr -d ' ') of $(sources kt | wc -l | tr -d ' ') files hold only the header)"
        say "compiled" "$cmd" ;;
      *)
        fb_java
        cmd="kotlinc -cp flatbuffers-java 26.12.11 (built from source) over every generated .kt and Main.kt; java"
        rm -rf "$work/kout" && mkdir -p "$work/kout"
        # shellcheck disable=SC2046
        "$kotlinc" -nowarn -cp "$work/fbjava" -d "$work/kout" $(sources kt) "$here/kotlin/Main.kt" >>"$log" 2>&1 \
          || say "fails" "$cmd: $(fail_line)"
        java -cp "$work/kout:$work/fbjava:$(dirname "$kotlinc")/../lib/kotlin-stdlib.jar" MainKt >>"$log" 2>&1 \
          || say "fails" "$cmd: round trip exit $?"
        say "round trip" "$cmd" ;;
    esac ;;
  thrift)
    need "$kotlinc" "kotlinc"
    lt=$(first "$tools/libthrift/libthrift-*.jar") sl=$(first "$tools/slf4j/slf4j-api-*.jar")
    co=$(first "$tools/coroutines/kotlinx-coroutines-core-jvm-*.jar")
    need "$lt" "libthrift"
    need "$sl" "slf4j-api"
    need "$co" "kotlinx-coroutines-core-jvm"
    cmd="kotlinc -cp libthrift:slf4j-api:kotlinx-coroutines-core-jvm over every generated .kt"
    rm -rf "$work/tout" && mkdir -p "$work/tout"
    # shellcheck disable=SC2046
    "$kotlinc" -nowarn -cp "$lt:$sl:$co" -d "$work/tout" $(sources kt) >>"$log" 2>&1 \
      || say "fails" "$cmd: $(fail_line)"
    say "compiled" "$cmd" ;;
  capnp)
    rt=$(first "$tools/capnp-runtime/runtime-*.jar")
    need "$rt" "the org.capnproto runtime jar"
    [ -n "$(sources java)" ] || say "not run" "no Java file was generated (capnpc-java writes Java; kotlinc does not compile it)"
    cmd="javac -cp org.capnproto:runtime over every generated .java"
    rm -rf "$work/cout" && mkdir -p "$work/cout"
    # shellcheck disable=SC2046
    javac -nowarn -cp "$rt" -d "$work/cout" $(sources java) >>"$log" 2>&1 \
      || say "fails" "$cmd: $(fail_line)"
    say "compiled" "$cmd" ;;
  *) say "not run" "no Kotlin check for target $target" ;;
esac
