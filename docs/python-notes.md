# pyrmathnbody: notes for Python users

## Number types

A scalar argument is a Python float or a Python int.
An f64 function uses the value as an f64.
An `_f32` function rounds each float argument to f32.
Both forms return Python floats.

```python
import pyrmathnbody as nb

print(nb.energy([1], [[0, 0, 0]], [[1, 0, 0]], 0))
print(nb.energy([0.1], [[0, 0, 0]], [[1, 0, 0]], 0.0))
print(nb.energy_f32([0.1], [[0, 0, 0]], [[1, 0, 0]], 0.0))
```

The program prints `0.5`, `0.05` and `0.05000000074505806`.

## Step counts

The argument `steps` must be an int from 0 to 2**32-1.
A float or an int out of range raises `ValueError`.

```python
import pyrmathnbody as nb

try:
    nb.leapfrog_kdk([1.0], [[0.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]], 0.0, 0.01, 1.5)
except ValueError as error:
    print(error)
```

The program prints `steps must be an integer in 0..2**32-1`.

## Lists, tuples and buffers

A body array is a sequence of three-value sequences.
A function that only reads an array takes lists and tuples.
A function that writes an array updates it in place and returns `None`.
Give such a function a list of lists.
A tuple raises `TypeError`.

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
acc = [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]
print(nb.accelerations(mu, pos, 0.0, acc))
print(acc)
```

The program prints `None` and `[[0.4, 0.0, 0.0], [-0.6, 0.0, 0.0]]`.

The compiled module also reads float buffers, such as `array.array` and `memoryview`.
A flat buffer holds three values for each body.
The ctypes layer takes sequences only.
NumPy is not a dependency.

```python
# not run
import array
import pyrmathnbody as nb

pos = array.array("d", [0.0, 0.0, 0.0, 1.0, 0.0, 0.0])
print(nb.closest_pair(pos))
```

## NaN and infinity

An array function checks its inputs and raises `InvalidInputError` for a value that is not finite.
A mass must be finite and at least 0.
The vector helpers `add`, `sub`, `scale`, `dot`, `cross` and `norm` do not check.
They return `inf` or `nan` as float arithmetic gives.

```python
import pyrmathnbody as nb

print(nb.dot([1.0, float("inf"), 0.0], [1.0, 1.0, 0.0]))
print(nb.norm([float("nan"), 0.0, 0.0]))
```

The program prints `inf` and `nan`.

## Errors

A failed call raises a subclass of `NbodyError`.
`InvalidInputError` is also a `ValueError`.
An invalid input has the status 1, and a result that does not exist has the status 2 (`NoValueError`).
The statuses 3, 4 and 5 give `NullPointerError`, `PanicError` and `UnknownError`.
The error has the fields `status`, `position`, `name`, `reason` and `detail`.
The status holds the kind in its low 8 bits and the one-based C argument position above them.
The field `position` is the zero-based C argument, or `None`.

```python
import pyrmathnbody as nb

try:
    nb.energy([-1.0], [[0.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]], 0.0)
except nb.NbodyError as error:
    print(type(error).__name__, error.status, error.position, error.name)
    print(isinstance(error, ValueError))
```

The program prints `InvalidInputError 257 0 mu` and `True`.
A vector of the wrong size raises `ValueError` before the call.

## Argument names

Each function has fixed parameter names.
You can use them as keyword arguments.
No function has a default value, so you must give each argument.

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.energy(mu=mu, pos=pos, vel=vel, softening=0.0))
```

The program prints `-0.05249999999999999`.
A missing argument raises `TypeError`.

## Threads and the GIL

The compiled module runs the Rust call with the GIL released.
The ctypes layer calls the C library through ctypes, which releases the GIL during the C call.
The C library keeps no state, so calls from several threads can overlap.
`python/tests/test_threads.py` runs every function on 8 threads and compares the results with a serial run.

## Which layer is in use

`import pyrmathnbody` uses the compiled module `pyrmathnbody._native_pyo3` when it is present.
Otherwise it uses the ctypes layer over the C library.
Both layers give the same names, signatures, error classes and result bits.
`pyrmathnbody.BACKEND` is the module in use.

```python
import pyrmathnbody as nb

print(nb.BACKEND.__name__ in ("pyrmathnbody._native_pyo3", "pyrmathnbody._functions"))
```

The program prints `True`.

## Differences from the Rust API

The Rust crate `ricemath-nbody` has one generic function for f32 and f64.
The Python package has two names: for example `energy` and `energy_f32`.
A Rust function takes slices of `[T; 3]`.
A Python function takes sequences of three-value sequences.
A Rust `Result` becomes a return value or an exception.
A Rust `Option` becomes a value or `None`.
`closest_pair` returns a tuple `(i, j, distance)`.
`linear_collision_time` returns a float, or `None` when no collision happens.
A Rust function that changes a slice changes the Python list in place and returns `None`.
The package does no unit conversion: use consistent length and time units.

## Source package and free-threaded Python

The source package holds the Rust sources and no built file.
The C functions are linked into the module file `_native_pyo3`, and the ctypes layer loads that file when no other C library is found.
The build of Python 3.14t uses `--no-default-features --features free-threaded`, which turns off abi3 and marks the module as safe without the interpreter lock.
