# Assistant catalog examples and search use the same C library as the Python step.
step "Python: assistant catalog, checker self-test and installed wheel resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" python3 tools/check_assistant.py pyrmathteos10 --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" python3 tools/check_assistant.py pyrmathteos10
target/wheel-venv/bin/python -I python/tests/test_assistant.py
