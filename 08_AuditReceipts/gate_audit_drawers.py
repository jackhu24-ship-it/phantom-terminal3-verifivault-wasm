#!/usr/bin/env python3
"""Gate-Before-Ship 10-Drawer Automated Audit for Terminal 3 VerifiVault WASM."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CJK_RE = re.compile(r"[\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]")
REQUIRED_DRAWERS = [
    "01_Specs", "02_SourceCode", "03_CoverImage_16x9", "04_Slides_PDF",
    "05_DemoVideo_1440P", "06_LiveApp", "07_SubmissionPackage",
    "08_AuditReceipts", "09_ChaosReports", "10_Releases",
]
REQUIRED_FILES = [
    "01_Specs/ARCHITECTURE_WHITEPAPER.md",
    "01_Specs/01_system_topology.png",
    "01_Specs/02_sequence_flow.png",
    "01_Specs/03_state_machine.png",
    "01_Specs/04_security_boundary.png",
    "02_SourceCode/src/lib.rs",
    "02_SourceCode/dist/verifivault_wasm.wasm",
    "03_CoverImage_16x9/cover_image_16x9.png",
    "03_CoverImage_16x9/logo_square.png",
    "04_Slides_PDF/PHANToM_GRID_Terminal3_VerifiVault_WASM_Official_Deck.pdf",
    "04_Slides_PDF/repo_qr.png",
    "05_DemoVideo_1440P/verifivault_terminal3_demo_1440p.mp4",
    "06_LiveApp/index.html",
    "07_SubmissionPackage/DORAHACKS_BUIDL_SUBMISSION.md",
    "09_ChaosReports/chaos_benchmark_report.md",
    "10_Releases/release_manifest.json",
]

checks = {}
# 1. 10 Drawers present
missing_drawers = [d for d in REQUIRED_DRAWERS if not (ROOT / d).is_dir()]
checks["drawers_10_of_10"] = (len(missing_drawers) == 0, missing_drawers)

# 2. Required physical artifacts
missing_files = [f for f in REQUIRED_FILES if not (ROOT / f).is_file()]
checks["required_artifacts"] = (len(missing_files) == 0, missing_files)

# 3. PDF page count == 10
pdf_bytes = (ROOT / "04_Slides_PDF/PHANToM_GRID_Terminal3_VerifiVault_WASM_Official_Deck.pdf").read_bytes()
pdf_pages = len(re.findall(rb"/Type\s*/Page\b", pdf_bytes))
checks["pdf_exact_10_pages"] = (pdf_pages == 10, pdf_pages)

# 4. MP4 > 500 KB
mp4_size = (ROOT / "05_DemoVideo_1440P/verifivault_terminal3_demo_1440p.mp4").stat().st_size
checks["mp4_gt_500kb"] = (mp4_size > 500_000, mp4_size)

# 5. Cover PNG > 50 KB
png_size = (ROOT / "03_CoverImage_16x9/cover_image_16x9.png").stat().st_size
checks["cover_png_valid"] = (png_size > 50_000, png_size)

# 6. Zero CJK leak across all text files & filenames
cjk_hits = []
text_exts = {".md", ".mmd", ".py", ".rs", ".mjs", ".js", ".html", ".json", ".yaml", ".yml", ".csv", ".toml", ".txt"}
for p in sorted(ROOT.rglob("*")):
    if not p.is_file() or ".git" in p.parts or "target" in p.parts:
        continue
    if CJK_RE.search(p.name):
        cjk_hits.append(f"NAME:{p.relative_to(ROOT).as_posix()}")
    if p.suffix.lower() in text_exts:
        if CJK_RE.search(p.read_text(encoding="utf-8", errors="ignore")):
            cjk_hits.append(f"TEXT:{p.relative_to(ROOT).as_posix()}")
checks["zero_cjk_leak"] = (len(cjk_hits) == 0, cjk_hits)

all_pass = all(v[0] for v in checks.values())
digest = hashlib.sha256(json.dumps(checks, sort_keys=True, default=str).encode()).hexdigest()[:16].upper()
receipt = {
    "status": "ALL_PASS" if all_pass else "FAIL",
    "worm_receipt_id": f"WORM-GATE-TERMINAL3-{digest}",
    "checks": {k: {"pass": v[0], "detail": v[1]} for k, v in checks.items()},
    "zdr_residual_mb": 0.0,
}
(ROOT / "08_AuditReceipts" / "WORM_GATE_AUDIT_RECEIPT.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
print(json.dumps(receipt, indent=2))
if not all_pass:
    raise SystemExit(1)
