# Current 0.9.3 Arena-data showcases

The single main-branch workflow compiles the native SDK on GitHub, records four
18-second scenarios and renders them at 1280×720 with Blender Workbench. Actual
SDK transforms drive the display; Blender does not generate character motion.

- **placement**: native balance, a real static collision box, host-supplied hazard
  requests, and removal of the object.
- **ownership**: protection, an external owner lock, hazard expiry, and fresh input.
- **reactions**: light/heavy physical impulses, followed by a native ShotTask.
- **recovery**: physical knockdown, explicitly supplied upright pickup pose, then
  same-actor native balance restoration. This is not an autonomous get-up.

The mannequin uses Arena's hybrid numeric rig and idle/bind reference. Original
animated idle remains a separate host path. Native balance/reactions are not
replaced with a clip. Full original-game parity and broader recovery cases are
not established by these tests. Reports and full traces accompany the renders.
