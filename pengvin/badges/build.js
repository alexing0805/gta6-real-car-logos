import { replaceBadge, replaceRAM } from "./mesh.js";
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
const mesh = (positions, meshOffset, start, end) => ({
  positions,
  meshOffset,
  start,
  end,
});
// Ford positions and meshlet tables are relative to the graphics section.
// Quality increases from the distant silhouette (0) to the ribbed face (3).
export const layouts = [
  {
    front: true,
    quality: 0,
    meshes: [mesh(96, 265984, 4421, 4547)],
  },
  {
    front: true,
    quality: 3,
    meshes: [mesh(1980112, 6902912, 18326, 21961)],
  },
  {
    front: true,
    quality: 2,
    meshes: [
      mesh(1215952, 5570640, 10920, 13783),
      mesh(3275280, 6612480, 4782, 7286),
    ],
  },
  {
    front: false,
    quality: 0,
    meshes: [mesh(96, 44640, 651, 766)],
  },
  {
    front: false,
    quality: 3,
    meshes: [mesh(96, 993808, 10183, 12773)],
  },
  {
    front: false,
    quality: 1,
    meshes: [mesh(96, 1007456, 8693, 9588), mesh(566608, 1154112, 4911, 5581)],
  },
];

const [file, virt] = Deno.args;
const buf = readFileSync(0);
const names = ["", "_hi", "_mid", "_pickup", "_pickup_hi", "_pickup_mid"].map(
  (s) => "caracara4x4" + s + ".zft",
);
const layout = layouts[names.indexOf(file)];
if (layout) {
  const raw = buf.subarray(Number(virt));
  for (const desc of layout.meshes) replaceBadge(raw, layout, desc);
} else {
  // RAM offsets include the virtual section. Only edit the grille.
  const slots = {
    "bison3800_hi.zft": [[9409184, 9785056, 32, 1285]],
    "bison3800_mid.zft": [[7696784, 8139872, 32, 1285], [
      7638080,
      8155568,
      16,
      1105,
    ]],
  };
  assert(Object.hasOwn(slots, file));
  for (const args of slots[file]) replaceRAM(buf, ...args);
}
writeFileSync(1, buf);
