---
id: report/visuals
aliases:
  - visuals
title: Leave visuals in the report
summary: Verify attaches a PNG that lets you see the real result, or states concretely why no picture is needed. Analysis and Cycle Report cite that material.
applies_when:
  step_kind: verify
  step_status: open
related:
  - step/verify/close
  - cycle/experiment/close
---

[When to read]
  When you decide what visuals to leave before closing Verify.
  When `gil close` refused with visual_citation_required · visual_declaration_conflict · WeakReason.
  When closing Analysis or Cycle Report was refused with a request to cite the material Verify attached.

[What visuals are]
  A PNG that makes the result in the real world visible to the eye. It is not an imagined picture drawn by the model.
  - Data · measurements          → a plot drawn by code (histogram · trend · comparison bars)
  - Structure · flow · dependencies → a diagram drawn by code (graphviz · mermaid, etc.)
  - UI · web page · document rendering → a screenshot of the real result shown in a headless or normal browser
  - File · setting changes       → a comparison table image placing before/after side by side, or a diff rendering
  - Build · test logs            → an image of the result table (with the raw log as evidence_files)
  AI-generated images, hand-drawn imagined sketches, and decorative images that do not show the result are not visuals.
  For source_kind, choose truthfully from captured (a real screen capture) · generated (drawn by code from data)
  · provided (supplied by the user).

[PNG limits]
  Only static PNG is accepted. Width and height are each 1–8192px, 16,777,216 pixels or fewer in total,
  and 16,777,216 bytes (16 MiB) or less per file. One close takes at most 8 new attachments,
  33,554,432 bytes (32 MiB) or less in total. The PNG must also pass full decoding and an integrity check.
  Resource limits also hold: 32 MiB decoder memory, 128 MiB decoding output, at most 4096 chunks.
  For example, a 1100×8671 PNG is refused because its height exceeds 8192px, even if the file is small.
  In the open Verify, split or shrink a long picture and check that text and numbers stay readable.
  The Core does not shrink or move attachments automatically, and does not edit the Report for you.

[Do now]
  While Verify is open, save the PNG inside the project and close with a typed close together with file evidence.
  In MCP, read this document with gil_help {project_root, topic: "report/visuals"}; in the CLI, with gil help report/visuals
  (alias: gil help visuals). No separate file is created and no record changes.

  Below is an example gil_close JSON that newly attaches two PNGs. Replace project_root and expected_owner with
  the real connection and the open Verify from gil_status. C3/S3 is an example and does not mean the current position.
  Write report from real observation. In a project with an approved plan, Verify saves document as is
  and report also states plan_document: <relative path>. A summary cannot be used.

```json
{
  "project_root": "/selected/project",
  "report": "execution: generated charts from the observed values of the two sources\nresult: compared the saved charts with the raw data\nevidence_files: |\n  report/earnings.png\n  report/targets.png\n",
  "expected_owner": {"kind": "step", "ref": "step:C3/S3"},
  "visuals": {
    "attachments": [
      {"key": "earnings", "path": "report/earnings.png", "source_kind": "generated", "source_description": "first chart drawn by code from observed values"},
      {"key": "targets", "path": "report/targets.png", "source_kind": "generated", "source_description": "second chart drawn by code from observed values"}
    ],
    "uses": [
      {"source": {"kind": "new", "key": "earnings"}, "caption": "first observation chart", "alt": "comparison of observed values", "purpose": "check the first result"},
      {"source": {"kind": "new", "key": "targets"}, "caption": "second observation chart", "alt": "observed values by comparison target", "purpose": "check the second result"}
    ],
    "declaration": {"state": "attached"}
  }
}
```

  Put uses directly under visuals, not inside declaration. Do not put a separate key in a uses item.
  A new attachment links through source.kind: new and source.key, and each attachment key is used exactly once.
  An attached declaration holds only state. Do not put reason · uses · attachments inside the declaration.

  To cite already-confirmed material in Analysis or Cycle Report, use the following source structure.
  owner is the Verify where the original material was confirmed, and expected_owner is the Analysis/Cycle you close now, so they differ.
  Copy asset_id and sha256 exactly from the Verify close receipt or from gil_report_visuals.
  The 1 and the repeated-0 hash below are only a structure example and cannot stand in for a real material ID/hash.

```json
{
  "attachments": [],
  "uses": [
    {"source": {"kind": "stored", "owner": {"kind": "step", "ref": "step:C3/S3"}, "asset_id": "1", "sha256": "0000000000000000000000000000000000000000000000000000000000000000"}, "caption": "earlier Verify result", "alt": "stored observation chart", "purpose": "basis for this interpretation"}
  ]
}
```

  This is the visuals value. For a non-Verify citation, omit declaration (do not write null either).
  stored takes no file path or temporary key. Do not use stored for a PNG you attach for the first time.

  If the check truly needs no picture (string match · exit code · single number comparison), write in not_needed
  **what stands in for the image**. A single word like "none" · "unneeded" is refused.

      declaration: {state: "not_needed", reason: "only compared that the sha256 of two files match; there is no screen"}

  If you tried to make one but could not, write the reason and follow_up in missing. Do not turn something missing into not needed.

[Invariants]
  A Verify in the visual report format (an odd-numbered format with a visual registry) does not close without a declaration.
  If evidence_files has an image file, it does not close as not_needed — attach it or write it as missing.
  If Verify attached material, that Cycle's Analysis and Cycle Report close only when they cite at least one of it.
  A citation writes the owner · asset_id · sha256 returned by the receipt or gil_report_visuals as a stored source,
  with attachments as an empty array and declaration omitted. The refusal also lists the material you can cite.
  You cannot add a picture to a closed Report later. If one is missing, make it anew in the next Cycle's Verify.
  A successful attachment is a successful save. About whether it showed on screen, say only what a person checked in Monitor.

[Common failures]
  Writing the result numbers in chat and closing without a picture as not_needed: "text only" — refused with WeakReason.
  Listing a plot PNG in evidence_files and still closing as not_needed — refused with visual_declaration_conflict.
  Sending Analysis as a plain text close — refused with visual_citation_required if Verify attached material.

[Related topics]
  step/verify/close
  cycle/experiment/close
