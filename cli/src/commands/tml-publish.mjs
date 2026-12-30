// swjs tml-publish: first upload or update of a tModLoader mod. The dry run reads the live item (and downloads its
// content into Steam's cache) so that it prints exactly the fields a write would send.
import { rmSync, writeFileSync } from 'node:fs'
import { writeMode } from '../confirm.mjs'
import { CommandError, UsageError } from '../errors.mjs'
import { CONFIRM_ENV, changeNoteProblems } from '../item.mjs'
import { itemUrl } from '../steam.mjs'
import { TML_APP_ID, planTml, readMod } from '../tml.mjs'
import { agreementMessage } from './common.mjs'

// Values of UgcItemVisibility in client.d.ts.
const VISIBILITIES = { public: 0, friends: 1, private: 2, unlisted: 3 }

export default {
    name: 'tml-publish',
    usage: 'tml-publish <mod-dir> <mod.tmod> [--changenote TEXT] [--visibility V] [--yes]',
    summary: 'Publish or update a tModLoader mod with the metadata tModLoader itself writes.',
    options: {
        changenote: { type: 'string', help: 'change note (default: "Version X has been published to tModLoader vY")' },
        visibility: { type: 'string', help: 'public, friends, private or unlisted (new items default to private)' },
        json: { type: 'boolean', help: 'print the plan or result as one JSON document' },
        yes: { type: 'boolean', help: `send to Steam; also needs ${CONFIRM_ENV}=1 in the environment` },
    },
    notes: [
        '<mod-dir> holds build.txt and workshop/titles.json (publishedFileId, titles, descriptions, dependencies).',
        'The dry run of an existing item needs the Steam client: it queries and downloads, and writes nothing.',
    ],
    min: 2,
    max: 2,
    async run({ values, positionals, out, env, steam }) {
        const mode = writeMode(values, env)
        const { visibility } = values
        if (visibility !== undefined && !Object.hasOwn(VISIBILITIES, visibility)) {
            throw new UsageError(`swjs tml-publish: unknown --visibility "${visibility}"`)
        }
        const mod = readMod(positionals[0], positionals[1])
        if (values.changenote !== undefined) mod.errors.push(...changeNoteProblems(values.changenote).map((p) => `changeNote: ${p}`))
        let session = null
        let plan = null
        const connect = async () => (session ??= await steam.connect({ appId: TML_APP_ID, env }))
        try {
            let remote = null
            let downloaded = null
            if (mod.id) {
                await connect()
                remote = await session.getTmlItem(mod.id)
                if (!remote) throw new CommandError(`Steam returned no item ${mod.id}`)
                if (remote.consumerAppId !== TML_APP_ID) throw new CommandError(`item ${mod.id} is not a tModLoader item`)
                if (remote.owner !== session.whoami().steamId64) mod.errors.push(`item ${mod.id} is owned by ${remote.owner}, not this account`)
                downloaded = await session.download(mod.id)
                out.say(`live item ${mod.id}:`)
                out.say(JSON.stringify(remote, null, 2))
            }
            plan = planTml(mod, { remote, downloaded, changeNote: values.changenote, visibility })
            out.say(`${mod.id ? 'update' : 'NEW item'}, fields to write:`)
            out.say(JSON.stringify(plan, null, 2))
            if (plan.errors.length > 0) throw new CommandError(`not ready, nothing was sent:\n  ${plan.errors.join('\n  ')}`)
            if (!mode.write) {
                out.result(plan, [`dry run: nothing was sent. After the user confirms this plan, run again with --yes and ${CONFIRM_ENV}=1.`])
                return 0
            }

            await connect()
            let id = mod.id
            let agreement = false
            if (!id) {
                const created = await session.createItem(TML_APP_ID)
                id = created.itemId
                agreement = created.agreement
                // Saved before uploading, so that a failed upload is retried on the same item.
                writeFileSync(mod.configPath, `${JSON.stringify({ ...mod.config, publishedFileId: id }, null, 2)}\n`)
                out.say(`created item ${id}`)
            }
            for (const [index, text] of plan.texts.entries()) {
                // Everything that is not per language goes with the first update.
                const shared = index > 0 ? {} : {
                    contentPath: plan.contentPath,
                    previewPath: plan.previewPath,
                    tags: plan.tags,
                    metadata: plan.metadata,
                    keyValueTags: {
                        remove: Object.keys(plan.keyValueTags),
                        add: Object.entries(plan.keyValueTags).map(([key, value]) => ({ key, value })),
                    },
                    ...(plan.visibility ? { visibility: VISIBILITIES[plan.visibility] } : {}),
                }
                const sent = await session.submit(id, { ...text, ...shared, changeNote: plan.changeNote }, { appId: TML_APP_ID })
                agreement ||= sent.agreement
                out.say(`sent ${text.language}`)
            }
            for (const dependency of plan.dependencies) await session.addDependency(id, dependency.id)
            if (agreement) throw new CommandError(agreementMessage(id, itemUrl(id)))
            out.result({ publishedFileId: id, url: itemUrl(id) }, [`published ${itemUrl(id)}`])
            return 0
        } finally {
            if (plan) rmSync(plan.contentPath, { recursive: true, force: true })
            session?.shutdown()
        }
    },
}
