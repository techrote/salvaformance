"""Bounded Salva worker-count experiment with independent competing CPU processes."""
import csv,itertools,os,pathlib,subprocess,sys,time
out=pathlib.Path(sys.argv[1]); out.mkdir(parents=True,exist_ok=True)
binary=sys.argv[2]; mode=sys.argv[3]; particles=int(sys.argv[4]); n=int(sys.argv[5])
threads=[1,2,4]
loads=[0,2,4]
busy="x=1\nwhile True: x=((x*1664525+1013904223)^(x>>5))&0xffffffff"
with (out/"scaling.csv").open("w") as f, (out/"phases.csv").open("w") as phase:
    f.write("background_workers,repeat,mode,particles,tiles,boundaries,threads,parallel,warmup,steps,mean_ms,p95_ms,mean_samples,min_samples,max_samples,mean_contacts,mean_empty_boundaries,mean_substeps,max_escaped_particles\n")
    phase.write("background_workers,repeat,record,mode,particles,tiles,threads,phase,mean_ms\n")
    # Interleave load/thread cases; reverse order on alternate repeats.
    combinations=list(itertools.product(loads,threads))
    for repeat in range(1,4):
        for load,worker in combinations if repeat%2 else reversed(combinations):
            procs=[]
            try:
                for _ in range(load):
                    procs.append(subprocess.Popen([sys.executable,"-c",busy],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL))
                time.sleep(.15)
                cmd=[binary,str(n),str(particles),mode,str(worker),"60","200"]
                r=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=180)
                rows=[l for l in r.stdout.splitlines() if l.startswith(mode+",")]
                assert len(rows)==1,(cmd,r.stdout)
                row=f"{load},{repeat},"+rows[0]
                f.write(row+"\n"); f.flush(); print(row,flush=True)
                phases=[l for l in r.stderr.splitlines() if l.startswith("phase,")]
                assert len(phases)==13,(cmd,r.stderr)
                for l in phases:
                    phase.write(f"{load},{repeat},"+l+"\n")
                phase.flush()
            finally:
                for p in procs:
                    p.terminate()
                for p in procs:
                    try: p.wait(timeout=2)
                    except subprocess.TimeoutExpired: p.kill();p.wait()
