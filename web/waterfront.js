'use strict';

function canalStreets(cx, cz, part) {
  const canal = -14;
  const block = 126;
  const ground = 0x8a8579;
  const sidewalk = 0xa29a8c;
  const asphalt = 0x555a5a;
  const paint = 0xc9c2a8;

  // The two embankments meet the quays and leave the canal open below its bridges.
  part(-4010, -0.46, 0, 7980, 0.99, 16000, ground);
  part(3996, -0.46, 0, 8008, 0.99, 16000, ground);
  const first = Math.ceil((cz - 850 - canal) / block);
  const last = Math.floor((cz + 110 - canal) / block);
  const middle = Math.round((cx - canal) / block);

  for (let avenue = middle - 6; avenue <= middle + 6; avenue++) {
    if (avenue === 0) continue;
    const x = canal + avenue * block;
    part(x, 0.075, 0, 17, 0.11, 16000, sidewalk);
    part(x, 0.12, 0, 11.2, 0.06, 16000, asphalt);
  }
  for (let street = first; street <= last; street++) {
    const z = canal + street * block;
    part(-4010, 0.088, z, 7980, 0.11, 17, sidewalk);
    part(3996, 0.088, z, 8008, 0.11, 17, sidewalk);
    part(-4010, 0.142, z, 7980, 0.06, 10.4, asphalt);
    part(3996, 0.142, z, 8008, 0.06, 10.4, asphalt);
    if (z < cz - 465 || z > cz + 30) continue;

    for (const offset of [-3, -2, -1, 1, 2, 3]) {
      const x = canal + (middle + offset) * block;
      if (x === canal) continue;
      // Paired zebra crossings sit just outside the intersection.
      for (const side of [-1, 1]) {
        for (let stripe = -3; stripe <= 3; stripe++) {
          part(x + stripe * 1.36, 0.158, z + side * 6.6, 0.52, 0.012, 2, paint);
        }
        part(x + side * 27, 0.179, z, 6, 0.014, 0.14, 0xaa976c);
      }
      if (Math.abs(offset) > 2) continue;
      const treeX = x + (street % 2 === 0 ? 1 : -1) * 7.1;
      const treeZ = z + 24;
      part(treeX, 0.225, treeZ, 1.85, 0.17, 5.5, 0x636950);
      streetTree(treeX, 0.31, treeZ, 1, part);
    }
  }
}

function streetTree(x, y, z, size, part) {
  part(x, y + size * 0.9, z, size * 0.23, size * 1.8, size * 0.24, 0x6d634e);
  part(x, y + size * 2.1, z, size * 1.85, size * 1.45, size * 1.65, 0x546447);
  part(x + size * 0.19, y + size * 2.9, z - size * 0.13, size * 1.24, size, size * 1.2, 0x637551);
}

function waterfront(cx, cz, part) {
  const center = -14;
  const stone = 0x817c70;
  const coping = 0xb4a18a;
  const iron = 0x344747;
  const green = 0x547065;
  const brass = 0xd8a76a;

  // The route runs down the service gap between the building rows at x=-28 and x=0.
  // Wide cross streets are centered at z=126*n-14.
  if (Math.abs(cx - center) > 160) return;
  canalStreets(cx, cz, part);
  const first = Math.ceil((cz - 810 + 14) / 126);
  const last = Math.floor((cz + 90 + 14) / 126);
  for (let block = first; block <= last; block++) {
    const crossing = block * 126 - 14;
    for (const side of [-1, 1]) {
      const quay = center + side * 6.1;
      const lampZ = crossing + (side < 0 ? 25 : 94);
      part(quay, 0.8, crossing + 63, 3, 2.2, 126, stone);
      part(quay, 1.98, crossing + 63, 3.1, 0.22, 126, coping);
      part(quay, 3.72, lampZ, 0.24, 3.3, 0.24, iron);
      part(quay, 5.36, lampZ, 0.85, 0.43, 0.75, brass);
      part(quay, 5.64, lampZ, 0.95, 0.14, 0.85, iron);
      if (crossing >= cz - 465 && crossing <= cz + 30) {
        const gardenZ = crossing + (side < 0 ? 91 : 23);
        part(quay, 2.19, gardenZ, 2.35, 0.22, 12, 0x696f50);
        part(quay + side * 1.09, 2.37, gardenZ, 0.35, 0.17, 3.4, 0x8d745c);
        streetTree(quay, 2.3, gardenZ - 3.2, 0.92, part);
        streetTree(quay, 2.3, gardenZ + 3.2, 1.12, part);
      }
    }

    const mooringSide = block % 2 === 0 ? 1 : -1;
    const landing = center + mooringSide * 4.3;
    const dockZ = crossing + 45;
    part(landing, 0.58, dockZ, 1.5, 0.62, 19, 0x66554b);
    for (const offset of [-8, 8]) {
      part(landing - mooringSide * 0.57, 0.96, dockZ + offset, 0.32, 1.92, 0.32, iron);
    }

    const boat = center + mooringSide * 2.15;
    const hull = block % 3 === 0 ? 0x9e5242 : 0x536965;
    part(boat, 0.55, dockZ, 2.65, 1.4, 15, hull);
    part(boat, 0.64, dockZ - 8.55, 1.85, 1.18, 2.2, hull);
    part(boat, 1.29, dockZ, 2.73, 0.18, 14.5, coping);
    part(boat, 2.06, dockZ + 3.5, 2.1, 1.35, 4.4, 0xa99d85);
    part(boat, 2.83, dockZ + 3.5, 2.4, 0.24, 4.85, iron);
    part(boat, 2.29, dockZ - 2.5, 1.8, 1.8, 4.8, hull);

    if (block % 2 !== 0) {
      const market = center - mooringSide * 5.8;
      const marketZ = crossing + 72;
      part(market, 3, marketZ, 1.9, 1.75, 10, stone);
      part(market, 4.12, marketZ, 3.4, 0.5, 12.4, green);
      part(market - mooringSide * 0.3, 4.42, marketZ, 2.8, 0.15, 12.4, coping);
      continue;
    }

    // Raised decks fit inside the cross streets. Even the lift frame tops out at 21 m.
    const liftBridge = block % 4 === 0;
    part(center, 6.6, crossing, 15.6, 1.1, 7.2, iron);
    part(center, 7.28, crossing, 15.6, 0.26, 7.35, stone);
    for (const side of [-1, 1]) {
      const abutment = center + side * 7.8;
      part(abutment, 3.32, crossing, 2.8, 6.64, 8.2, stone);
      part(center + side * 10.7, 5.48, crossing, 4.1, 3.8, 7.25, stone);
      part(center + side * 14.5, 3.67, crossing, 3.6, 3.8, 7.25, stone);
      part(center + side * 17.75, 1.82, crossing, 3.2, 3.64, 7.25, stone);
      part(center, 8.03, crossing + side * 3.5, 15.5, 1.23, 0.2, green);
      if (liftBridge) {
        part(abutment, 13.65, crossing, 2.4, 12.9, 6.4, green);
        part(abutment, 20.44, crossing, 3.5, 1.12, 7.2, iron);
      }
    }
    if (liftBridge) part(center, 19, crossing, 15.6, 0.85, 1.4, green);
  }
}
