"""Compare every recorded frame and particle; fail closed on differences."""
import math, struct, sys
from pathlib import Path
a,b,n,steps=sys.argv[1:]
n,steps=int(n),int(steps)
stride=32+16*n
a,b=Path(a).read_bytes(),Path(b).read_bytes()
assert len(a)==len(b)==stride*steps, (len(a),len(b),stride*steps)
max_abs=0.0
max_escaped=0
for tick in range(steps):
    off=tick*stride
    ah=struct.unpack_from("<QQQQ",a,off); bh=struct.unpack_from("<QQQQ",b,off)
    assert ah==bh, f"tick {tick}: counters differ {ah} != {bh}"
    max_escaped=max(max_escaped,ah[0])
    for i,(x,y) in enumerate(zip(struct.unpack_from(f"<{4*n}f",a,off+32),struct.unpack_from(f"<{4*n}f",b,off+32))):
        assert math.isfinite(x) and math.isfinite(y)
        max_abs=max(max_abs,abs(x-y))
        assert math.isclose(x,y,rel_tol=1e-6,abs_tol=1e-6), f"tick={tick}, scalar={i}: {x} != {y}"
assert max_escaped==0, f"fixture escapes in both variants: {max_escaped}"
print(f"PASS frames={steps} particles={n} compared_scalars={steps*n*4} max_abs={max_abs:.9g} bit_identical={a==b} escapes={max_escaped}")
