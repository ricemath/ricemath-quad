step "assistant: descriptions, examples, search questions and installed package resource"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py tests/assistant
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py tests/assistant
python3 -I -m unittest discover -s tests/assistant -p 'test_*.py'
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" python3 tools/check_assistant.py pyrmathquad --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" python3 tools/check_assistant.py pyrmathquad
# The wheel environment is built and installed by the Python gate step.
env -u PYTHONPATH -u RICEMATH_QUAD_LIB target/wheel-venv/bin/python -I python/tests/test_assistant.py
env -u PYTHONPATH -u RICEMATH_QUAD_LIB target/wheel-venv/bin/python -I tools/check_assistant.py pyrmathquad --self-test
env -u PYTHONPATH -u RICEMATH_QUAD_LIB target/wheel-venv/bin/python -I tools/check_assistant.py pyrmathquad
