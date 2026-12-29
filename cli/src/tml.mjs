// What tModLoader writes on a mod's Workshop item (WorkshopSocialModule._PublishMod and
// SteamedWraps.ModifyUgcUpdateHandle*). Pure file and data logic, no Steam calls. Re-check it after a tML update.
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, copyFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { CommandError } from './errors.mjs'
import { MAX_DESCRIPTION_BYTES, MAX_TITLE_BYTES, byteLength } from './item.mjs'

export const TML_APP_ID = 1281930
// Steam codes of the game's nine languages. english and schinese are required, the rest are sent when listed.
export const TML_LANGUAGES = ['english', 'schinese', 'german', 'italian', 'french', 'spanish', 'russian', 'brazilian', 'polish']
const REQUIRED_LANGUAGES = TML_LANGUAGES.slice(0, 2)
const MAX_METADATA_CHARS = 5000
const HAN = /\p{Script=Han}/u

// .tmod header: "TMOD", tML version, SHA1[20], signature[256], int32 length, mod name, mod version.
// Strings are .NET BinaryWriter strings: a 7-bit encoded byte length, then UTF-8.
export function readTmod(file) {
    const data = readFileSync(file)
    let at = 0
    const take = (n) => {
        if (at + n > data.length) throw new CommandError(`truncated .tmod file: ${file}`)
        at += n
        return data.subarray(at - n, at)
    }
    const string = () => {
        let length = 0
        for (let shift = 0; ; shift += 7) {
            const byte = take(1)[0]
            length |= (byte & 0x7f) << shift
            if (byte < 0x80) break
            if (shift >= 28) throw new CommandError(`bad string length in ${file}`)
        }
        return take(length).toString('utf8')
    }
    if (take(4).toString('latin1') !== 'TMOD') throw new CommandError(`not a .tmod file: ${file}`)
    const tmlVersion = string()
    const hash = take(20).toString('base64')
    take(256 + 4)
    const name = string()
    return { name, version: string(), tmlVersion, hash }
}

export function parseBuildTxt(text) {
    const pairs = text.split(/\r?\n/).filter((line) => line.includes('='))
    return Object.fromEntries(pairs.map((line) => [line.slice(0, line.indexOf('=')).trim(), line.slice(line.indexOf('=') + 1).trim()]))
}

// System.Version ordering: numeric parts, a missing part sorts below 0.
export function compareVersions(a, b) {
    const parts = (v) => {
        if (!/^\d+(\.\d+){1,3}$/.test(v)) throw new CommandError(`not a version: "${v}"`)
        return v.split('.').map(Number)
    }
    const [x, y] = [parts(a), parts(b)]
    for (let i = 0; i < 4; i += 1) {
        const diff = (x[i] ?? -1) - (y[i] ?? -1)
        if (diff !== 0) return Math.sign(diff)
    }
    return 0
}

const branch = (tmlVersion) => tmlVersion.split('.').slice(0, 2).join('.')

function tmodFiles(folder) {
    return readdirSync(folder, { recursive: true })
        .map(String)
        .filter((f) => f.endsWith('.tmod'))
        .sort()
        .map((f) => path.join(folder, f))
}

// Reads <ModDir>: build.txt, workshop/titles.json, the descriptions and the preview. `errors` block a write.
export function readMod(modDir, tmodPath) {
    const dir = path.resolve(modDir)
    const tmod = readTmod(tmodPath)
    const build = parseBuildTxt(readFileSync(path.join(dir, 'build.txt'), 'utf8'))
    const configPath = path.join(dir, 'workshop', 'titles.json')
    const config = JSON.parse(readFileSync(configPath, 'utf8'))
    const errors = []
    if (config.appId !== undefined && config.appId !== TML_APP_ID) errors.push(`titles.json appId is ${config.appId}, not ${TML_APP_ID}`)
    if (tmod.name !== path.basename(dir)) errors.push(`the .tmod is ${tmod.name}, not ${path.basename(dir)}`)
    if (tmod.version !== build.version) errors.push(`the .tmod version ${tmod.version} differs from build.txt ${build.version}; rebuild`)
    if (!build.author) errors.push('build.txt needs an author')

    const listed = Object.keys({ ...config.titles, ...config.descriptions })
    const unknown = listed.filter((language) => !TML_LANGUAGES.includes(language))
    if (unknown.length > 0) errors.push(`titles.json has unsupported languages: ${unknown.join(', ')}`)
    const languages = TML_LANGUAGES.filter((l) => REQUIRED_LANGUAGES.includes(l) || listed.includes(l))
    const texts = languages.map((language) => {
        const title = config.titles?.[language]
        const file = config.descriptions?.[language]
        if (!title || !file) throw new CommandError(`titles.json needs titles.${language} and descriptions.${language}`)
        const body = readFileSync(path.join(dir, 'workshop', file), 'utf8').trim()
        const description = `${body}[quote=tModLoader ${tmod.name}]\nDeveloped By ${build.author}[/quote]`
        if (byteLength(title) > MAX_TITLE_BYTES) errors.push(`${language} title is over ${MAX_TITLE_BYTES} bytes`)
        if (byteLength(description) >= MAX_DESCRIPTION_BYTES) errors.push(`${language} description is over ${MAX_DESCRIPTION_BYTES} bytes`)
        for (const [what, text] of [['title', title], ['description', body]]) {
            if (language !== 'schinese' && HAN.test(text)) errors.push(`${language} ${what} contains Chinese`)
            if (language === 'schinese' && !HAN.test(text)) errors.push(`schinese ${what} has no Chinese`)
        }
        return { language, title, description }
    })

    const preview = ['workshop/preview.gif', 'workshop/preview.png', 'icon_workshop.png', 'icon.png']
        .map((p) => path.join(dir, p))
        .find(existsSync)
    if (!preview || statSync(preview).size >= 1024 * 1024) errors.push('need a preview image under 1 MB')

    const references = (build.modReferences ?? '').split(',').map((r) => r.split('@')[0].trim()).filter(Boolean)
    const dependencies = references.map((name) => ({ name, id: String(config.dependencies?.[name] ?? '') }))
    for (const d of dependencies) {
        if (!/^\d+$/.test(d.id)) errors.push(`titles.json needs dependencies.${d.name} (the Workshop id of that mod)`)
    }

    const id = String(config.publishedFileId ?? '')
    if (id && !/^\d+$/.test(id)) throw new CommandError(`publishedFileId in ${configPath} is not a number`)
    return { dir, tmod, tmodPath: path.resolve(tmodPath), build, config, configPath, id: id === '0' ? '' : id, texts, preview, dependencies, errors }
}

// Stages the content folder and derives every field to write. `remote` is the live item (null for a new one) and
// `downloaded` its installed folder: an upload replaces the whole folder, so other tML versions are copied from it.
export function planTml(mod, { remote = null, downloaded = null, changeNote, visibility } = {}) {
    const { tmod, build } = mod
    const errors = [...mod.errors]
    const hashes = [tmod.hash]
    const content = mkdtempSync(path.join(os.tmpdir(), 'tml-workshop-'))
    if (remote) {
        const kv = remote.keyValueTags
        if (kv.name !== tmod.name) errors.push(`the item belongs to mod "${kv.name ?? ''}", not ${tmod.name}`)
        // "version" is written as 0.0.0; the published mod versions are in versionsummary ("tML:mod;...").
        const published = [kv.version, ...(kv.versionsummary ?? '').split(';').map((e) => e.split(':')[1])].filter(Boolean)
        const highest = published.sort(compareVersions).at(-1)
        if (!highest) errors.push('the item has no tModLoader version tags')
        else if (compareVersions(tmod.version, highest) <= 0) errors.push(`version ${tmod.version} is not above the published ${highest}`)
        if (!downloaded) throw new CommandError('an update needs the downloaded content of the item')
        cpSync(downloaded, content, { recursive: true })
        let old = []
        if (remote.metadata) {
            try {
                old = JSON.parse(remote.metadata).modVersionHashes ?? []
            } catch {
                throw new CommandError('the metadata of the item is not JSON; refusing to overwrite it')
            }
        }
        hashes.push(...old.filter((h) => h !== tmod.hash))
    }

    const target = path.join(content, branch(tmod.tmlVersion))
    rmSync(target, { recursive: true, force: true })
    // One summary entry per other tML version; its newest build wins.
    const others = new Map()
    for (const file of tmodFiles(content)) {
        const other = readTmod(file)
        const key = branch(other.tmlVersion)
        const seen = others.get(key)
        if (key !== branch(tmod.tmlVersion) && (!seen || compareVersions(other.tmlVersion, seen.tmlVersion) > 0)) others.set(key, other)
    }
    mkdirSync(target, { recursive: true })
    copyFileSync(mod.tmodPath, path.join(target, `${tmod.name}.tmod`))

    const modside = build.side || 'Both'
    const versionsummary = [tmod, ...others.values()].map((t) => `${t.tmlVersion}:${t.version}`).join(';')
    const keyValueTags = {
        name: tmod.name,
        author: build.author ?? '',
        modside,
        homepage: build.homepage ?? '',
        modloaderversion: tmod.tmlVersion,
        // tML forces this tag to 0.0.0 before submitting (WorkshopHelper); the real version is in versionsummary.
        version: '0.0.0',
        modreferences: mod.dependencies.map((d) => d.name).join(', '),
        versionsummary,
    }
    while (JSON.stringify({ modVersionHashes: hashes }).length >= MAX_METADATA_CHARS) hashes.pop()

    return {
        appId: TML_APP_ID,
        publishedFileId: mod.id || null,
        texts: mod.texts,
        contentPath: content,
        contentFiles: readdirSync(content, { recursive: true, withFileTypes: true })
            .filter((e) => e.isFile())
            .map((e) => path.relative(content, path.join(e.parentPath ?? e.path, e.name)))
            .sort(),
        previewPath: mod.preview ?? null,
        tags: [...new Set([...(remote?.tags ?? []), modside, '1.4.4'])],
        keyValueTags,
        metadata: JSON.stringify({ modVersionHashes: hashes }),
        // null leaves the visibility of an existing item unchanged.
        visibility: visibility ?? (mod.id ? null : 'private'),
        dependencies: mod.dependencies.filter((d) => !remote?.children.includes(d.id)),
        changeNote: changeNote ?? `Version ${tmod.version} has been published to tModLoader v${tmod.tmlVersion}`,
        errors,
    }
}
