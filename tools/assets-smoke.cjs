'use strict';
const assert = require('node:assert/strict');
const {spawn} = require('node:child_process');
const readline = require('node:readline');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');

const bin = process.env.SPEEDRUN_MAKER_BIN || path.join(
  __dirname, '..', 'target', 'release', process.platform === 'win32' ? 'speedrun-maker.exe' : 'speedrun-maker',
);

async function withMaker(project, assetDb, test) {
  const args = ['--mcp', '--empty', '--project', project];
  if (assetDb) args.push('--asset-db', assetDb);
  const child = spawn(bin, args, {stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true});
  const closed = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', resolve);
  });
  closed.catch(() => {});
  child.stdin.on('error', () => {});
  const reader = readline.createInterface({input: child.stdout})[Symbol.asyncIterator]();
  const timer = setTimeout(() => child.kill(), 15000);
  let id = 0;

  async function call(method, params) {
    const requestId = ++id;
    child.stdin.write(JSON.stringify({jsonrpc: '2.0', id: requestId, method, params}) + '\n');
    const line = await Promise.race([reader.next(), closed.then(() => ({done: true}))]);
    assert(!line.done, 'MCP closed before sending a reply');
    const response = JSON.parse(line.value);
    assert.equal(response.id, requestId);
    assert.equal(response.error, undefined);
    return response.result;
  }

  try {
    const initialized = await call('initialize', {protocolVersion: '2025-06-18'});
    assert.equal(initialized.serverInfo.name, 'speedrun-maker-virtual');
    return await test((name, args) => call('tools/call', {name, arguments: args}));
  } finally {
    child.stdin.end();
    try {
      await closed;
    } finally {
      clearTimeout(timer);
    }
  }
}

function data(reply) {
  assert.equal(reply.isError, false, reply.content[0].text);
  return JSON.parse(reply.content[0].text);
}

async function run() {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'maker-assets-'));
  const assetDb = path.join(dir, 'assets.db');
  const source = path.join(dir, 'source.json');
  const destination = path.join(dir, 'destination.json');
  const definition = {version: 1, nodes: [
    {id: 'housing', shape: 'box', size: [2, 1, 1], color: '#665544'},
  ]};
  const asset = {name: 'ac-unit', tags: 'industrial rooftop hvac', definition};

  try {
    const key = await withMaker(source, assetDb, async rpc => {
      const {viewport} = data(await rpc('maker_preview', {revision: 0}));
      assert.match(viewport, /^http:\/\/127\.0\.0\.1:[0-9]+$/);
      async function save() {
        const response = await fetch(viewport + '/api/assets', {
          method: 'POST',
          headers: {'Content-Type': 'application/json', 'X-Speedrun-Maker': '1', Origin: viewport},
          body: JSON.stringify(asset),
          signal: AbortSignal.timeout(5000),
        });
        const body = await response.text();
        assert(response.ok, `POST /api/assets returned ${response.status}: ${body}`);
        return JSON.parse(body);
      }
      const first = await save();
      assert.equal(first.created, true);
      assert.equal(typeof first.key, 'string');
      assert(first.key.length > 0);
      const duplicate = await save();
      assert.equal(duplicate.created, false);
      assert.equal(duplicate.key, first.key);
      return first.key;
    });

    const catalog = {saved: true, query: 'roof hvac'};
    const ops = [
      {op: 'import_model', key, id: 'copy'},
      {op: 'add', object: {id: 'one', prefab: 'copy', position: [0, 0, 0]}},
    ];
    await withMaker(destination, assetDb, async rpc => {
      const {matches} = data(await rpc('maker_catalog', catalog));
      assert.equal(matches.filter(match => match.key === key).length, 1);

      async function assertEmpty() {
        const project = data(await rpc('maker_inspect', {}));
        assert.equal(project.revision, 0);
        assert.deepEqual(project.objects, []);
        assert.deepEqual(data(await rpc('maker_inspect', {model: '*'})).models, []);
      }

      const draft = data(await rpc('maker_edit', {base_revision: 0, dry_run: true, ops}));
      assert.equal(draft.revision, 0);
      assert.equal(draft.dry_run, true);
      assert.equal(draft.changed_count, 1);
      await assertEmpty();

      const missingKey = key.slice(0, -1) + (key.endsWith('0') ? '1' : '0');
      const invalid = await rpc('maker_edit', {
        base_revision: 0,
        ops: [...ops, {op: 'import_model', key: missingKey, id: 'missing'}],
      });
      assert.equal(invalid.isError, true);
      await assertEmpty();

      const imported = data(await rpc('maker_edit', {base_revision: 0, ops}));
      assert.equal(imported.revision, 1);
      assert.deepEqual(imported.changed_ids, ['one']);
      const saved = JSON.parse(await fs.readFile(destination, 'utf8'));
      assert.equal(saved.objects.one.prefab, 'copy');
      assert.equal(saved.models.copy.nodes[0].id, 'housing');
      assert.deepEqual(saved.models.copy.nodes[0].size, [2, 1, 1]);
    });

    await withMaker(destination, undefined, async rpc => {
      const {models} = data(await rpc('maker_inspect', {model: '*'}));
      assert.deepEqual(models, ['copy']);
      assert.equal(data(await rpc('maker_inspect', {})).revision, 1);
    });

    await withMaker(path.join(dir, 'disabled.json'), undefined, async rpc => {
      assert.equal((await rpc('maker_catalog', catalog)).isError, true);
      assert.equal((await rpc('maker_edit', {base_revision: 0, ops})).isError, true);
      assert.equal(data(await rpc('maker_inspect', {})).revision, 0);
    });

    console.log('Shared asset database smoke passed: registration, deduplication, discovery, atomic import, and opt-in.');
  } finally {
    await fs.rm(dir, {recursive: true, force: true});
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
