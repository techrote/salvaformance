"""Assess finite state and escape invariants, quantify cross-run trajectory spread."""
import itertools,json,math,pathlib,statistics,struct,sys
root=pathlib.Path(sys.argv[1]); label=sys.argv[2]; n=int(sys.argv[3]); ticks=int(sys.argv[4])
stride=32+16*n
states={}
rows=[]
for variant in ["stock","candidate"]:
    for repeat in range(1,5):
        p=root/f"{label}-{variant}-{repeat}.bin"
        b=p.read_bytes()
        assert len(b)==stride*ticks,(p,len(b))
        headers=[struct.unpack_from("<QQQQ",b,i*stride) for i in range(ticks)]
        escapes=max(h[0] for h in headers)
        state=struct.unpack_from(f"<{4*n}f",b,(ticks-1)*stride+32)
        assert all(math.isfinite(x) for x in state),p
        states[(variant,repeat)]=state
        rows.append({"variant":variant,"repeat":repeat,"max_escapes":escapes,"min_contacts":min(h[2] for h in headers),"max_contacts":max(h[2] for h in headers)})
def distance(a,b):
    pos=math.sqrt(sum((a[i]-b[i])**2+(a[i+1]-b[i+1])**2 for i in range(0,len(a),4))/n)
    vel=math.sqrt(sum((a[i+2]-b[i+2])**2+(a[i+3]-b[i+3])**2 for i in range(0,len(a),4))/n)
    return pos,vel
pairs={}
for ka,kb in itertools.combinations(states,2):
    category="stock-stock" if ka[0]==kb[0]=="stock" else "candidate-candidate" if ka[0]==kb[0]=="candidate" else "stock-candidate"
    pairs.setdefault(category,[]).append(distance(states[ka],states[kb]))
summary={k:{"pairs":len(v),"position_rms_median":statistics.median(x[0] for x in v),"position_rms_max":max(x[0] for x in v),"velocity_rms_median":statistics.median(x[1] for x in v),"velocity_rms_max":max(x[1] for x in v)} for k,v in pairs.items()}
result={"case":label,"particles":n,"ticks":ticks,"runs":rows,"spread":summary,"zero_escapes":all(x["max_escapes"]==0 for x in rows)}
print("PARALLEL_STABILITY "+json.dumps(result),flush=True)
# Fail the controlled zero-escape invariant rather than claim trajectory equality.
assert result["zero_escapes"],label
