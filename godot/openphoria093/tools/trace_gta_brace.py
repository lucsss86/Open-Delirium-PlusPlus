#!/usr/bin/env python3
"""Static string references in an explicitly supplied PE; never executes the game.

This inventories leads. An immediate reference is not proof of a recovered task,
function boundary, call graph, or numerical parity. No binary is included here.
Requires pefile and capstone. Usage: trace_gta_brace.py GTAIV.exe report.json
"""
import hashlib
import json
from pathlib import Path
import struct
import sys

import capstone
import pefile


def trace(path):
    data = Path(path).read_bytes()
    pe = pefile.PE(data=data)
    if pe.FILE_HEADER.Machine != 0x14C:
        raise ValueError("This analysis is for the supplied GTA IV x86 PE")
    base = pe.OPTIONAL_HEADER.ImageBase
    names = ["NMBrace", "braceForImpact", "headLook", "bodyBalance", "hazardAwareness", "HazardAwareness"]
    strings = {}
    targets = {}
    for name in names:
        offsets = []
        start = 0
        while (start := data.find(name.encode() + b"\0", start)) >= 0:
            va = base + pe.get_rva_from_offset(start)
            offsets.append({"file_offset": hex(start), "va": hex(va)})
            targets[va] = name
            start += len(name) + 1
        strings[name] = offsets
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.skipdata = True
    references = []
    decoded = 0
    for sec in pe.sections:
        if not sec.Characteristics & 0x20000000:
            continue
        # First find literal candidate words, then disassemble only bounded
        # windows. Exact instruction alignment remains an explicit limitation.
        body = sec.get_data()
        for va, name in targets.items():
            start = 0
            word = struct.pack("<I", va)
            while (start := body.find(word, start)) >= 0:
                for back in range(1, 7):
                    off = start - back
                    if off < 0:
                        continue
                    addr = base + sec.VirtualAddress + off
                    ins = next(md.disasm_lite(body[off:off + 15], addr), None)
                    decoded += 1
                    if ins is None or ins[2] not in ("push", "mov", "lea", "cmp"):
                        continue
                    if hex(va) not in ins[3] or not off <= start < off + ins[1]:
                        continue
                    references.append({"string": name, "instruction_va": hex(addr),
                                       "instruction": ins[2] + " " + ins[3],
                                       "alignment": "candidate; containing function not established"})
                start += 4
    return {"source_sha256": hashlib.sha256(data).hexdigest(), "size": len(data),
            "method": "PE section mapping and bounded Capstone x86 decoding; no execution",
            "capstone_version": capstone.__version__, "decoded_windows": decoded,
            "strings": strings, "candidate_references": references,
            "limits": ["No function boundaries or controller dependencies proven.",
                       "Absence of a named string does not prove absence of a behavior.",
                       "This is not a reconstructed HazardAwareness subsystem or parity validation."]}


if __name__ == "__main__":
    result = trace(sys.argv[1])
    Path(sys.argv[2]).write_text(json.dumps(result, indent=2) + "\n")
    print(f"Static trace: {len(result['candidate_references'])} candidate references; "
          f"Capstone {result['capstone_version']}; no game execution")
