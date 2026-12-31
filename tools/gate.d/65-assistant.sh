step "Assistant: examples, search questions, self-test and installed wheel resource"
case "$(uname -s)" in
  Darwin) assistant_lib="$PWD/target/release/libricemath_nbody_capi.dylib" ;;
  *) assistant_lib="$PWD/target/release/libricemath_nbody_capi.so" ;;
esac
PYTHONPATH=python RICEMATH_NBODY_LIB="$assistant_lib" python3 tools/check_assistant.py pyrmathnbody --self-test
PYTHONPATH=python RICEMATH_NBODY_LIB="$assistant_lib" python3 tools/check_assistant.py pyrmathnbody
RICEMATH_NBODY_LIB="$assistant_lib" RICEMATH_NBODY_ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" node --test tests/assistant.mjs
