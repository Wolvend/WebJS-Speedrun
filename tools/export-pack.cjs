'use strict';

const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const THREE = require('../web/vendor/three.min.js');

// Match the editor's primitive dimensions and tessellation.
const shapes = {
  box: new THREE.BoxGeometry(1, 1, 1),
  cylinder: new THREE.CylinderGeometry(0.5, 0.5, 1, 12),
  sphere: new THREE.SphereGeometry(0.5, 12, 8),
  cone: new THREE.ConeGeometry(0.5, 1, 12),
  torus: new THREE.TorusGeometry(0.39, 0.11, 8, 18),
};
const aligned = size => Math.ceil(size / 4) * 4;

function makeGlb(model) {
  const gltf = {
    asset: { version: '2.0', generator: 'WebJS Speedrun Maker' },
    scene: 0,
    scenes: [{ name: model.name, nodes: [] }],
    nodes: [],
    meshes: [],
    materials: [],
    accessors: [],
    bufferViews: [],
    buffers: [],
    extras: { id: model.id, category: model.category },
  };
  const chunks = [];
  const primitives = new Map();
  const materials = new Map();
  const meshes = new Map();
  let byteLength = 0;

  function addAccessor(list, count, type, target, bounds = {}) {
    const indices = target === 34963;
    const elementSize = indices ? 2 : 4;
    const bytes = Buffer.alloc(aligned(list.length * elementSize));
    for (let i = 0; i < list.length; i++) {
      if (indices) bytes.writeUInt16LE(list[i], i * elementSize);
      else bytes.writeFloatLE(list[i], i * elementSize);
    }
    const bufferView = gltf.bufferViews.length;
    gltf.bufferViews.push({
      buffer: 0,
      byteOffset: byteLength,
      byteLength: list.length * elementSize,
      target,
    });
    chunks.push(bytes);
    byteLength += bytes.length;
    const accessor = gltf.accessors.length;
    gltf.accessors.push({
      bufferView,
      componentType: indices ? 5123 : 5126,
      count,
      type,
      ...bounds,
    });
    return accessor;
  }

  function primitive(shape) {
    if (primitives.has(shape)) return primitives.get(shape);
    if (!Object.hasOwn(shapes, shape)) throw new Error('Unknown primitive: ' + shape);
    const geometry = shapes[shape];
    const { position, normal, uv } = geometry.attributes;
    geometry.computeBoundingBox();
    const texcoords = uv.array.map((value, i) => i % 2 ? 1 - value : value);
    const definition = {
      attributes: {
        POSITION: addAccessor(position.array, position.count, 'VEC3', 34962, {
          min: geometry.boundingBox.min.toArray(),
          max: geometry.boundingBox.max.toArray(),
        }),
        NORMAL: addAccessor(normal.array, normal.count, 'VEC3', 34962),
        TEXCOORD_0: addAccessor(texcoords, uv.count, 'VEC2', 34962),
      },
      indices: addAccessor(geometry.index.array, geometry.index.count, 'SCALAR', 34963),
    };
    primitives.set(shape, definition);
    return definition;
  }

  function material(hex) {
    if (!/^#[0-9a-f]{6}$/i.test(hex)) throw new Error('Invalid part color: ' + hex);
    const key = hex.toLowerCase();
    if (materials.has(key)) return materials.get(key);

    // THREE converts the catalog's sRGB hex to the linear factors glTF expects.
    const color = new THREE.Color(key);
    const index = gltf.materials.length;
    gltf.materials.push({
      name: key,
      pbrMetallicRoughness: {
        baseColorFactor: [color.r, color.g, color.b, 1],
        roughnessFactor: 0.76,
        metallicFactor: 0.12,
      },
    });
    materials.set(key, index);
    return index;
  }

  for (const part of model.parts) {
    const materialIndex = material(part.color);
    const key = part.shape + ':' + materialIndex;
    if (!meshes.has(key)) {
      meshes.set(key, gltf.meshes.length);
      gltf.meshes.push({
        name: part.shape + ' ' + part.color,
        primitives: [{ ...primitive(part.shape), material: materialIndex }],
      });
    }
    const euler = new THREE.Euler(...part.r.map(THREE.MathUtils.degToRad), 'XYZ');
    const rotation = new THREE.Quaternion().setFromEuler(euler).toArray();
    gltf.scenes[0].nodes.push(gltf.nodes.length);
    gltf.nodes.push({
      name: part.shape + ' ' + (gltf.nodes.length + 1),
      mesh: meshes.get(key),
      translation: part.p,
      rotation,
      scale: part.s,
    });
  }

  gltf.buffers.push({ byteLength });
  const json = Buffer.from(JSON.stringify(gltf), 'utf8');
  const paddedJson = Buffer.alloc(aligned(json.length), 0x20);
  json.copy(paddedJson);
  const header = Buffer.alloc(20);
  header.write('glTF', 0, 'ascii');
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(header.length + paddedJson.length + 8 + byteLength, 8);
  header.writeUInt32LE(paddedJson.length, 12);
  header.write('JSON', 16, 'ascii');
  const binaryHeader = Buffer.alloc(8);
  binaryHeader.writeUInt32LE(byteLength, 0);
  binaryHeader.write('BIN\0', 4, 'ascii');
  return Buffer.concat([header, paddedJson, binaryHeader, ...chunks]);
}

function exportPack(executable, directory) {
  const catalog = JSON.parse(execFileSync(path.resolve(executable), ['--catalog-json'], {
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
  }));
  if (!Array.isArray(catalog) || catalog.length === 0) {
    throw new Error('The executable returned an empty or invalid catalog.');
  }

  const ids = new Set();
  const entries = catalog.map(model => {
    const { id, name, category, parts } = model;
    if (!/^[a-z0-9-]+$/.test(id) || ids.has(id)) {
      throw new Error('Invalid or duplicate catalog ID: ' + id);
    }
    if (!Array.isArray(parts) || parts.length === 0) {
      throw new Error('Missing parts for ' + id);
    }
    ids.add(id);
    const entry = {
      id,
      name,
      category,
      parts: parts.length,
      model: 'models/' + id + '.glb',
      recipe: 'recipes/' + id + '.json',
    };
    return { entry, model, glb: makeGlb(model) };
  });

  // An existing export stays intact if a caller repeats the command.
  fs.mkdirSync(directory);
  fs.mkdirSync(path.join(directory, 'models'));
  fs.mkdirSync(path.join(directory, 'recipes'));
  for (const { entry, model, glb } of entries) {
    fs.writeFileSync(path.join(directory, entry.model), glb);
    fs.writeFileSync(path.join(directory, entry.recipe), JSON.stringify(model, null, 2) + '\n');
  }
  fs.writeFileSync(path.join(directory, 'manifest.json'), JSON.stringify({
    version: 1,
    models: entries.map(({ entry }) => entry),
  }, null, 2) + '\n');
  return entries.length;
}

try {
  if (process.argv.length !== 4) throw new Error('Usage: node tools/export-pack.cjs EXE NEW_DIRECTORY');
  const count = exportPack(process.argv[2], process.argv[3]);
  console.log('Exported ' + count + ' GLBs and editable JSON recipes to ' + process.argv[3]);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
