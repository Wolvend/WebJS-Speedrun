"""Test Ushbar Workbench's real HTTP MCP client in an isolated account directory."""
import argparse, json, os, secrets, subprocess, sys, tempfile, urllib.request, urllib.error
from pathlib import Path

sys.path.insert(0, os.environ["USHBAR_SOURCE"])
from workbench_mcp_connections import MCPConnections

parser = argparse.ArgumentParser(description="Build and verify a Speedrun scene through Ushbar Workbench.")
parser.add_argument("--demo", type=Path, help="Save the verified demo to a new project file")
parser.add_argument("--plan",default="SES/WBW/GWG/RTR",help="Bottom-up plan, with at least two furnished floors")
parser.add_argument("--seed",type=int,default=21)
args=parser.parse_args()
rows=args.plan.split("/")
if not 2<=len(rows)<=32 or not 1<=len(rows[0])<=32 or any(len(r)!=len(rows[0]) or set(r)-set("ESBWGLRT") for r in rows):
    parser.error("Use 2 to 32 rows of equal width with bay codes")
if not 0<=args.seed<2**32:
    parser.error("Seed must be a u32")
if args.demo and (args.demo.exists() or args.demo.suffix!=".json"):
    parser.error("Choose an unused .json filename")
with tempfile.TemporaryDirectory() as tmp:
    os.environ["LOCALAPPDATA"] = tmp
    name = "USHBAR_MCP_SPEEDRUN"
    os.environ[name] = secrets.token_urlsafe(32)
    file = Path(tmp)/"demo.json"
    client = MCPConnections(tmp if os.name != "nt" else None)
    proc = subprocess.Popen([os.environ["SPEEDRUN_MAKER_BIN"],"--empty","--project",str(file),"--ushbar"],
                            stdout=subprocess.PIPE,text=True)
    try:
        url=proc.stdout.readline().strip().split(" ")[-1]+"/mcp"
        assert url.startswith("http://127.0.0.1:")
        for headers in [{},{"Authorization":"Bearer invalid"},{"Origin":"https://example.org","Authorization":"Bearer "+os.environ[name]}]:
            req=urllib.request.Request(url,b'{}',headers={"Content-Type":"application/json",**headers})
            try:
                urllib.request.urlopen(req,timeout=3)
                raise AssertionError("Expected denied request")
            except urllib.error.HTTPError as e:
                assert e.code==403
        os.environ[name+"_ENDPOINT"]=url
        saved=client.save(dict(name="Speedrun fixture",url=url,authEnv=name))
        row=client.connect(saved["id"],saved["generation"])
        assert row["status"]=="connected",row.get("detail")
        tools={t["name"]:t["toolHash"] for t in row["tools"] if t["callable"]}
        assert len(tools)==5, list(tools)
        def run(tool,**args):
            receipt=client.call(row["id"],row["generation"],tool,args,tools[tool],secrets.token_hex(16),confirmed=True)
            assert not receipt["isError"] and not receipt["truncated"],receipt["text"][:100]
            return json.loads(receipt["text"])
        revision=run("maker_inspect",track="*")["revision"]
        ops=[dict(op="build",id="arcade",plan=args.plan,seed=args.seed,position=[4,0,4],yaw=180,stairs=True)]
        preview=run("maker_edit",base_revision=revision,ops=ops,dry_run=True)
        rooms=len(rows)*len(rows[0])
        stairs=len(rows)-int(rows[-1][-1] in "RT")
        assert preview["changed_count"]==rooms+stairs
        commit=run("maker_edit",base_revision=revision,ops=ops)
        assert commit["revision"]==1
        before=json.loads(file.read_text())["objects"]
        run("maker_edit",base_revision=1,ops=[dict(op="furnish",id="arcade-0-0",room="office",seed=3)])
        assert json.loads(file.read_text())["objects"]["arcade-0-0"]["variant"]//4==2
        assert run("maker_history",action="undo",base_revision=2)["revision"]==3
        assert json.loads(file.read_text())["objects"]==before
        if args.demo:
            with args.demo.open("xb") as dst:
                dst.write(file.read_bytes())
        print(f"Ushbar HTTP MCP: 5 tools, preview, {rooms} bays + {stairs} stair sections, refit, undo, 3 denials passed")
    finally:
        proc.terminate()
        proc.wait(timeout=5)
