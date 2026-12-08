# pyrmathteos10

Python bindings of ricemath-teos10, a Rust implementation of TEOS-10 seawater functions.
The wheel holds the C library of the crate and calls it through ctypes (standard library only).

```sh
pip install pyrmathteos10
```

```python
import pyrmathteos10 as rm
```

Each function has an f64 form and an `_f32` twin. See `docs/python.md` in the repository for the API.
