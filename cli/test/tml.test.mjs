import { test } from 'node:test'
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { main } from '../src/cli.mjs'
import { compareVersions, readTmod } from '../src/tml.mjs'
import { ME, capture, tempDir } from './helpers.mjs'

const tmodBytes = (tml, hashByte, name, version) => {
    const s = (t) => Buffer.concat([Buffer.from([Buffer.byteLength(t)]), Buffer.from(t)])
    return Buffer.concat([Buffer.from('TMOD'), s(tml), Buffer.alloc(20, hashByte), Buffer.alloc(260), s(name), s(version)])
}

function fixture(publishedFileId) {
    const root = tempDir('tml')
    const dir = path.join(root, 'Demo')
    mkdirSync(path.join(dir, 'workshop'), { recursive: true })
    writeFileSync(path.join(dir, 'build.txt'), 'author = me\nversion = 0.2.0\nside = Client\nmodReferences = Lib@1.0\n')
    writeFileSync(path.join(dir, 'workshop', 'en.txt'), 'English text.')
    writeFileSync(path.join(dir, 'workshop', 'zh.txt'), '中文说明。')
    writeFileSync(path.join(dir, 'workshop', 'preview.png'), 'png')
    writeFileSync(path.join(dir, 'workshop', 'titles.json'), JSON.stringify({
        appId: 1281930,
        publishedFileId,
        titles: { english: 'Demo', schinese: '演示' },
        descriptions: { english: 'en.txt', schinese: 'zh.txt' },
        dependencies: { Lib: '42' },
    }))
    const tmod = path.join(root, 'Demo.tmod')
    writeFileSync(tmod, tmodBytes('2026.9.1.0', 1, 'Demo', '0.2.0'))
    // The live content: an older build for the same tML version and one for another.
    const live = path.join(root, 'live')
    for (const [folder, tml] of [['2026.9', '2026.9.0.0'], ['2025.6', '2025.6.3.0']]) {
        mkdirSync(path.join(live, folder), { recursive: true })
        writeFileSync(path.join(live, folder, 'Demo.tmod'), tmodBytes(tml, 2, 'Demo', '0.1.0'))
    }
    return { dir, tmod, live }
}

function fakeSteam(live, version = '0.1.0') {
    const sent = []
    const session = {
        whoami: () => ({ steamId64: ME }),
        getTmlItem: async () => ({
            owner: ME, consumerAppId: 1281930, tags: ['QoL', '1.4.4'], children: [],
            keyValueTags: { name: 'Demo', version: '0.0.0', versionsummary: `2026.9.0.0:${version}` }, metadata: '{"modVersionHashes":["OLD="]}',
        }),
        download: async () => live,
        createItem: async () => { sent.push(['create']); return { itemId: '77' } },
        submit: async (id, details) => { sent.push(['submit', id, details]); return {} },
        addDependency: async (id, child) => { sent.push(['dependency', id, child]) },
        shutdown: () => {},
    }
    return { sent, steam: { connect: async () => session } }
}

async function run(args, steam, env = {}) {
    const io = capture()
    const code = await main(['tml-publish', ...args], { ...io, env, steam })
    return { code, io }
}

test('reads the header and compares versions like System.Version', () => {
    const { tmod } = fixture('5')
    assert.deepEqual(readTmod(tmod), { name: 'Demo', version: '0.2.0', tmlVersion: '2026.9.1.0', hash: Buffer.alloc(20, 1).toString('base64') })
    assert.equal(compareVersions('0.10', '0.9'), 1)
    assert.equal(compareVersions('1.0', '1.0.0'), -1)
})

test('dry run of an update prints every field and sends nothing', async () => {
    const { dir, tmod, live } = fixture('5')
    const { sent, steam } = fakeSteam(live)
    const { code, io } = await run([dir, tmod, '--json'], steam)
    assert.equal(code, 0, io.err)
    const plan = JSON.parse(io.out)
    assert.equal(plan.keyValueTags.versionsummary, '2026.9.1.0:0.2.0;2025.6.3.0:0.1.0')
    assert.equal(plan.keyValueTags.modreferences, 'Lib')
    assert.equal(plan.keyValueTags.version, '0.0.0')
    assert.match(plan.changeNote, /^Version 0\.2\.0 /)
    assert.equal(Object.keys(plan.keyValueTags).length, 8)
    assert.deepEqual(plan.tags, ['QoL', '1.4.4', 'Client'])
    assert.equal(JSON.parse(plan.metadata).modVersionHashes[1], 'OLD=')
    assert.deepEqual(plan.contentFiles, [path.join('2025.6', 'Demo.tmod'), path.join('2026.9', 'Demo.tmod')])
    assert.equal(plan.visibility, null)
    assert.match(plan.texts[0].description, /\[quote=tModLoader Demo\]\nDeveloped By me\[\/quote\]$/)
    assert.equal(sent.length, 0)
})

test('a version that is not above the published one is refused', async () => {
    const { dir, tmod, live } = fixture('5')
    const { sent, steam } = fakeSteam(live, '0.2.0')
    const { code, io } = await run([dir, tmod, '--yes'], steam, { WORKSHOP_WRITE_CONFIRMED: '1' })
    assert.equal(code, 1)
    assert.match(io.err, /not above/)
    assert.equal(sent.length, 0)
})

test('a confirmed first upload creates a private item, saves the id and adds the dependency', async () => {
    const { dir, tmod } = fixture('0')
    const { sent, steam } = fakeSteam(null)
    const { code, io } = await run([dir, tmod, '--yes'], steam, { WORKSHOP_WRITE_CONFIRMED: '1' })
    assert.equal(code, 0, io.err)
    assert.deepEqual(sent.map((s) => s[0]), ['create', 'submit', 'submit', 'dependency'])
    assert.equal(sent[1][2].visibility, 2)
    assert.equal(sent[1][2].language, 'english')
    assert.equal(sent[2][2].contentPath, undefined)
    assert.equal(JSON.parse(readFileSync(path.join(dir, 'workshop', 'titles.json'))).publishedFileId, '77')
    rmSync(path.dirname(dir), { recursive: true })
})

test('every language listed in titles.json is sent, and unsupported ones are refused', async () => {
    const { dir, tmod } = fixture('0')
    const file = path.join(dir, 'workshop', 'titles.json')
    const config = JSON.parse(readFileSync(file, 'utf8'))
    config.titles.german = 'Demo DE'
    config.descriptions.german = 'en.txt'
    writeFileSync(file, JSON.stringify(config))
    const { sent, steam } = fakeSteam(null)
    const { code, io } = await run([dir, tmod, '--yes'], steam, { WORKSHOP_WRITE_CONFIRMED: '1' })
    assert.equal(code, 0, io.err)
    assert.deepEqual(sent.filter((s) => s[0] === 'submit').map((s) => s[2].language), ['english', 'schinese', 'german'])

    config.titles.japanese = 'Demo JA'
    writeFileSync(file, JSON.stringify(config))
    const refused = await run([dir, tmod], fakeSteam(null).steam)
    assert.equal(refused.code, 1)
    assert.match(refused.io.err, /unsupported languages: japanese/)
})
