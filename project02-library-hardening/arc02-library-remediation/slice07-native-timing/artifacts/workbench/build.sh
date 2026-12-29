#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 2 ]]; then
   echo "usage: $0 NATIVE_REPOSITORY NEW_BUILD_DIRECTORY" >&2
   exit 1
fi
repo=$(cd "$1" && pwd)
out=$2
mkdir "$out"
out=$(cd "$out" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
for pair in support topic; do
   if [[ $pair == support ]]; then
      base=7b6b58d8201a1f42245a09f20c024806bd9ae6ec
      fixed=9ddc23bffd6f9ef5924e902a99bf65c21d4de22e
   else
      base=7b81177915645a8fc1e95d16a323e716c81c2d06
      fixed=11bbf635f64a4259fbe253fb6e43d15db854d46d
   fi
   test "$(git -C "$repo" diff --name-only "$base" "$fixed")" = src/toolkit.cpp
   mkdir "$out/$pair-src" "$out/$pair-base-lib" "$out/$pair-fixed-lib"
   git -C "$repo" archive "$base" | tar -xf - -C "$out/$pair-src"
   src="$out/$pair-src"
   build="$out/$pair-build"
   cmake -S "$src/cmake" -B "$build" -DBUILD_AS_LIBRARY=ON \
      -DCMAKE_BUILD_TYPE=Debug -DCMAKE_CXX_STANDARD=20 -DCMAKE_OSX_DEPLOYMENT_TARGET=13.3
   cmake --build "$build" --parallel "${JOBS:-4}"
   cp "$build/libverovio.dylib" "$out/$pair-base-lib/libverovio.dylib"
   git -C "$repo" show "$fixed:src/toolkit.cpp" > "$src/src/toolkit.cpp"
   cmake --build "$build" --parallel "${JOBS:-4}"
   cp "$build/libverovio.dylib" "$out/$pair-fixed-lib/libverovio.dylib"
   clang++ -std=c++20 -mmacosx-version-min=13.3 \
      -DBROTLI_STATIC -DDEBUG -DNO_DARMS_SUPPORT -DNO_RUNTIME \
      -I "$src/include" -I "$src/include/vrv" -I "$src/include/hum" \
      -I "$src/libmei/dist" -I "$src/libmei/addons" -I "$src/external/json" \
      -I "$src/external/pugixml/src" -I "$src/external/midifile/include" \
      -I "$src/external/tuning-library/include" "$here/timing.cpp" \
      -L "$build" -lverovio -Wl,-rpath,"$build" -o "$out/$pair-driver"
done
for pair in support topic; do
   for state in base fixed; do
      python3 "$here/run.py" --driver "$out/$pair-driver" \
         --library-dir "$out/$pair-$state-lib" --data "$out/$pair-src/data" \
         --state "$state" --output "$out/$pair-$state-results.json"
   done
done
python3 "$here/compare.py" "$out"
