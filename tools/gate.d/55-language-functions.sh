step "Language parity: each language against the C header and the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
case "$(uname -s)" in
  Darwin) rm_lib=target/release/libricemath_nbody_capi.dylib ;;
  *) rm_lib=target/release/libricemath_nbody_capi.so ;;
esac
if [ -f "$rm_lib" ]; then python3 -I tools/check_language_functions.py --exports "$rm_lib"; fi
