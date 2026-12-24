// SPDX-License-Identifier: GPL-2.0-only
// Compiled in CI and appended to the site's worker, sharing only its GitHub session reader.
async function feedbackAPI(req: Request, env: any, ctx: any): Promise<Response> {
  const url = new URL(req.url), origin = 'https://nekodrop.studiozhe.com'
  const page = url.pathname.startsWith('/feedback/')
  const admin = url.pathname.startsWith('/feedback/admin/')
  const op = url.pathname.slice('/api/feedback/'.length)
  const now = Date.now(), day = 86400000, cutoff = now - 90 * day
  const headers = {'Cache-Control':'private, no-store','Referrer-Policy':'no-referrer',
    'X-Content-Type-Options':'nosniff','Cross-Origin-Resource-Policy':'same-origin',
    'Content-Security-Policy':"default-src 'self'; base-uri 'none'; object-src 'none'; frame-ancestors 'none'; form-action 'none'"}
  const reply = (body: unknown, status = 200) => Response.json(body, {status, headers})
  function check(test: unknown, status = 400): asserts test { if (!test) throw status }
  const db = env.BUG_DB, files = env.BUG_FILES
  const stmt = (sql: string, ...params: any[]) => db.prepare(sql).bind(...params)
  const first = (...a: Parameters<typeof stmt>) => stmt(...a).first()
  const rows = async (...a: Parameters<typeof stmt>) => (await stmt(...a).all()).results
  const encode = (s: string) => new TextEncoder().encode(s)
  const hash = async (s: string) => [...new Uint8Array(await crypto.subtle.digest('SHA-256',encode(s)))].map(b=>b.toString(16).padStart(2,'0')).join('')
  const decode = (s: string) => Uint8Array.from(atob(s), c=>c.charCodeAt(0))
  const base64 = (b: Uint8Array) => {
    let s = ''
    for(let i=0;i<b.length;i+=8192) s+=String.fromCharCode(...b.subarray(i,i+8192))
    return btoa(s)
  }
  const ownerId = '166991689'
  const playerId = async (id: string) => (await hash('race/v1/'+id)).slice(0,20)
  const states = ['new','working','waiting','resolved','closed']
  const validId = (id: unknown) => typeof id==='string' && /^[a-f0-9]{32}$/.test(id)
  const token = req.headers.get('Authorization')
  // Resolve only public GitHub identity data. Both sources are server-side:
  // a browser-provided numeric ID is never sufficient to grant access.
  async function resolveAccount(login: string) {
    const request = (url: string, accept: string) => fetch(url, {
      redirect:'manual', signal:AbortSignal.timeout(6500),
      headers:{'User-Agent':'NekoDrop-Website/1.0','Accept':accept}
    }).catch(()=>null)
    const api = await request('https://api.github.com/users/'+login,'application/vnd.github+json')
    if (api?.status===404) throw 404
    if (api?.ok) {
      const u:any = await api.json().catch(()=>null)
      if (u) {
        check(u.type==='User' && Number.isSafeInteger(u.id) && u.id>0 && typeof u.login==='string' && u.login.toLowerCase()===login.toLowerCase(),422)
        return {login:u.login,id:u.id}
      }
    }
    // GitHub's anonymous REST quota is shared by requests from an egress IP.
    // On failure require an exact, non-redirecting GitHub profile with matching
    // canonical URL, account handle and numeric ID. Never read user bio markup.
    const url = 'https://github.com/'+login
    const page = await request(url,'text/html')
    if(page?.status===404) throw 404
    check(page?.ok && page.headers.get('content-type')?.toLowerCase().includes('text/html'),502)
    const head = (await page.text()).split(/<\/head\s*>/i,1)[0]
    const meta = new Map<string,string>()
    for(const [tag] of head.matchAll(/<meta\s+[^>]*>/gi)) {
      const name = /\s(?:property|name)=["']([^"']+)["']/i.exec(tag)?.[1]
      const value = /\scontent=["']([^"']+)["']/i.exec(tag)?.[1]
      if(name && value && !meta.has(name)) meta.set(name,value)
    }
    const canonical = meta.get('octolytics-dimension-user_login')
    const uid = meta.get('octolytics-dimension-user_id')
    check(meta.get('og:type')==='profile' && meta.get('og:url')?.toLowerCase()===url.toLowerCase(),502)
    check(canonical?.toLowerCase()===login.toLowerCase() && meta.get('profile:username')?.toLowerCase()===login.toLowerCase(),502)
    check(uid && /^[1-9]\d{0,15}$/.test(uid) && Number.isSafeInteger(Number(uid)),502)
    return {login:canonical,id:Number(uid)}
  }
  async function identity() {
    let player: string | undefined, login = ''
    if (token) {
      if (!/^Bearer [a-f0-9]{64}$/.test(token) || !['list','detail'].includes(op) || page) return
      player = (await first('SELECT player FROM tokens WHERE fingerprint=? AND expires>?',await hash(token.slice(7)),now))?.player
    } else {
      const cookie = req.headers.get('Cookie')?.match(/(?:^|; *)__Host-ndrace=([0-9a-f]{64})(?:;|$)/)?.[1]
      if (!cookie) return
      const obj = await env.INSTALLERS.get('race/v1/session/'+await hash(cookie))
      const session = obj && await obj.json()
      if (!session || session.key !== '' || !(session.expires>now)) return
      player = session.player
      login = session.login
    }
    if (!player) return
    const owner = player === await playerId(ownerId)
    if (!owner && !await first('SELECT player FROM admins WHERE player=?',player)) return
    return {player,owner,login}
  }
  async function quota(name: string, span: number, limit: number) {
    const bucket = Math.floor(now/span)
    const r = await first('INSERT INTO quotas(bucket,expires,hits) VALUES(?,?,1) ON CONFLICT(bucket) DO UPDATE SET hits=hits+1 WHERE hits<? RETURNING hits',
      await hash(name+':'+bucket),(bucket+1)*span,limit)
    check(r,429)
  }
  async function cleanup() {
    await db.batch([stmt('DELETE FROM reports WHERE id IN (SELECT id FROM reports WHERE created<? LIMIT 50)',cutoff),
      stmt('DELETE FROM quotas WHERE expires<=?',now),stmt('DELETE FROM tokens WHERE expires<=?',now)])
  }
  try {
    // Same Pages production project, D1, R2 and quotas. Never accept preview hosts.
    const backup = url.origin==='https://nekodrop-studiozhe.pages.dev'
    const publicPath = ['/feedback/','/feedback/index.html','/feedback/ui.css','/feedback/app.js'].includes(url.pathname)
    check(url.origin===origin || (backup && (publicPath || url.pathname==='/api/feedback/submit' || url.pathname==='/api/feedback/status')),404)
    const source = req.headers.get('Origin')
    check(!source || source===url.origin,403)
    if (page) {
      check(req.method==='GET'||req.method==='HEAD',405)
      const gated = admin && !(await identity())
      const res = await env.ASSETS.fetch(gated ? new Request(origin+'/feedback/login/') : req)
      const out = new Response(res.body,res)
      for(const [k,v] of Object.entries(headers)) out.headers.set(k,v)
      return out
    }
    const photo = /^image\/([a-f0-9]{32})\/([0-3])$/.exec(op)
    check(req.method===(photo?'GET':'POST'),405)
    const isPublic = op==='submit'||op==='status'
    const user = isPublic ? null : await identity()
    check(isPublic || user,403)
    check(isPublic || photo || token || source===origin,403)
    const ip = req.headers.get('CF-Connecting-IP') || 'unknown'
    if (isPublic) await quota(op+':'+ip,600000,op==='submit'?15:90)
    let body: any = {}
    if (!photo) {
      check(/^application\/json(?:;|$)/i.test(req.headers.get('Content-Type')||''),415)
      const max = op==='submit'?6300000:8192
      check(Number(req.headers.get('Content-Length'))<=max,413)
      const reader = req.body?.getReader()
      check(reader)
      const decoder = new TextDecoder()
      let raw = '', bytes = 0
      for (;;) {
        const {value,done} = await reader.read()
        if (done) break
        bytes+=value.length
        if (bytes>max) { await reader.cancel(); throw 413 }
        raw+=decoder.decode(value,{stream:true})
      }
      try { body = JSON.parse(raw+decoder.decode()) } catch { throw 400 }
      check(body && typeof body==='object' && !Array.isArray(body))
    }
    const id = photo?.[1] || body.id
    check(env.BUG_KEY_V1 && db && files,503)
    const key = await crypto.subtle.importKey('raw',decode(env.BUG_KEY_V1.trim()),'AES-GCM',false,['encrypt','decrypt'])
    async function seal(tag: string, data: Uint8Array) {
      const iv = crypto.getRandomValues(new Uint8Array(12))
      const cipher = await crypto.subtle.encrypt({name:'AES-GCM',iv,additionalData:encode(tag)},key,data)
      const out = new Uint8Array(cipher.byteLength+12)
      out.set(iv); out.set(new Uint8Array(cipher),12)
      return out
    }
    async function unseal(tag: string, data: Uint8Array) {
      return new Uint8Array(await crypto.subtle.decrypt({name:'AES-GCM',iv:data.slice(0,12),additionalData:encode(tag)},key,data.slice(12)))
    }
    const pack = async (tag: string, obj: unknown) => base64(await seal(tag,encode(JSON.stringify(obj))))
    const unpack = async (tag: string, str: string) => JSON.parse(new TextDecoder().decode(await unseal(tag,decode(str))))
    if (isPublic) {
      check(validId(id) && typeof body.key==='string' && /^[a-f0-9]{64}$/.test(body.key))
      const lookup = await hash(id+':'+body.key)
      const record = await first('SELECT id,state,created,updated FROM reports WHERE id=? AND lookup=? AND created>=?',id,lookup,cutoff)
      if (op==='status') {
        check(record,404)
        const history = await rows('SELECT revision,stamp,state,message FROM progress WHERE report=? ORDER BY revision DESC LIMIT 100',id)
        for (const h of history) h.message = await unpack(id+':reply:'+h.revision,h.message)
        return reply({...record,history})
      }
      if (record) return reply({ok:true})
      const {fields,logs,images,email=""} = body
      check(Array.isArray(fields) && fields.length===1 && typeof fields[0]==='string')
      const length = [...fields[0].trim()].length
      check(length>=10 && length<=200 && fields[0]===fields[0].trim())
      check(typeof email==='string' && email.length<=254 && (!email || /^[^\s@]+@[^\s@.]+(?:\.[^\s@.]+)+$/.test(email)))
      // Require an actual captured window, even on an idle machine with zero anomalies.
      check(Number.isSafeInteger(logs?.unix_ms) && logs.unix_ms>0 && !logs.snapshot_unavailable)
      check(Array.isArray(logs.log_entries) && Array.isArray(logs.recent_diagnostics))
      check(Number.isSafeInteger(logs.log_window?.events) && logs.log_window.events>=logs.log_entries.length)
      check(logs.system?.windows && typeof logs.system.windows==='object')
      check(logs?.schema===1 && typeof logs.version==='string' && /^[0-9]{1,4}(\.[0-9]{1,4}){2}$/.test(logs.version))
      check(encode(JSON.stringify(logs)).length<=650000,413)
      check(Array.isArray(images) && images.length<=4)
      const blobs = images.map(s=>{
        check(typeof s==='string' && s.length<=1398104 && /^[A-Za-z0-9+/]+={0,2}$/.test(s))
        let b: Uint8Array
        try { b=decode(s) } catch { throw 400 }
        check(b.length<=1048576 && b[0]===255 && b[1]===216 && b[2]===255 && b.at(-2)===255 && b.at(-1)===217)
        return b
      })
      await quota('all',day,500)
      await quota('create:'+ip,day,30)
      const folder = 'images/'+crypto.randomUUID()+'/'
      const payload = await pack(id+':body',{fields,logs,email})
      const label = await pack(id+':title',fields[0].slice(0,200))
      const written: string[] = []
      try {
        for(let n=0;n<blobs.length;n++) {
          const name = folder+n
          await files.put(name,await seal(name,blobs[n]))
          written.push(name)
        }
        const inserted = await stmt("INSERT OR IGNORE INTO reports(id,lookup,created,updated,version,state,label,payload,folder,images) VALUES(?,?,?,?,?,'new',?,?,?,?)",
          id,lookup,now,now,logs.version,label,payload,folder,images.length).run()
        if(!inserted.meta.changes) {
          if(written.length) await files.delete(written)
          check(await first('SELECT id FROM reports WHERE id=? AND lookup=? AND created>=?',id,lookup,cutoff),409)
        }
      } finally {
        // A lost D1 acknowledgement may still mean a successful insert.
        // Unreferenced encrypted objects expire under the same R2 lifecycle.
        ctx.waitUntil(cleanup().catch(()=>{}))
      }
      return reply({ok:true})
    }
    check(user,403)
    if(op==='me') {
      ctx.waitUntil(cleanup().catch(()=>{}))
      return reply({login:user.login,owner:user.owner,admins:user.owner?await rows('SELECT github_id,login FROM admins ORDER BY login'):[]})
    }
    if(op==='grant'||op==='remove') {
      check(user.owner,403)
      if(op==='grant') {
        check(typeof body.login==='string',422)
        const raw = body.login.trim()
        const login = /^(?:@|(?:https:\/\/)?github\.com\/)?([a-z0-9-]{1,39})\/?$/i.exec(raw)?.[1]
        check(login && !login.startsWith('-') && !login.endsWith('-') && !login.includes('--'),422)
        const acct = await resolveAccount(login)
        const uid = String(acct.id)
        check(uid!==ownerId,409)
        await stmt('INSERT OR REPLACE INTO admins(player,github_id,login) VALUES(?,?,?)',await playerId(uid),uid,acct.login).run()
      } else {
        check(typeof body.uid==='string' && /^\d{1,18}$/.test(body.uid) && body.uid!==ownerId)
        const player = await playerId(body.uid)
        await db.batch([stmt('DELETE FROM tokens WHERE player=?',player),stmt('DELETE FROM admins WHERE player=?',player)])
      }
      return reply({ok:true})
    }
    if(op==='revoke') {
      await stmt('DELETE FROM tokens WHERE player=?',user.player).run()
      return reply({ok:true})
    }
    if(op==='token') {
      const secret = [...crypto.getRandomValues(new Uint8Array(32))].map(n=>n.toString(16).padStart(2,'0')).join('')
      const expires = now+7*day
      await stmt('INSERT OR REPLACE INTO tokens(player,fingerprint,expires) VALUES(?,?,?)',user.player,await hash(secret),expires).run()
      return reply({secret,expires})
    }
    if(op==='list') {
      const before = body.before || {created:now+1,id:''}
      check(Number.isSafeInteger(before.created)&&typeof before.id==='string')
      const state = body.state || ''
      check(!state || states.includes(state))
      const counts = await rows('SELECT state,COUNT(*) AS total FROM reports WHERE created>=? GROUP BY state',cutoff)
      const page = await rows("SELECT id,created,updated,state,version,label,images FROM reports WHERE created>=? AND (created,id)<(?,?) AND (?='' OR state=?) ORDER BY created DESC,id DESC LIMIT 51",cutoff,before.created,before.id,state,state)
      const more = page.length>50
      if(more) page.pop()
      for (const row of page) row.label = await unpack(row.id+':title',row.label)
      return reply({counts,items:page,more})
    }
    check(validId(id),404)
    if(op==='update') {
      const {state,message,revision} = body
      check(states.includes(state) && typeof message==='string' && message.length<=1500 && Number.isSafeInteger(revision) && revision>=0)
      const note = await pack(id+':reply:'+(revision+1),message.trim())
      const result = await db.batch([
        stmt('INSERT INTO progress(report,revision,stamp,state,message,actor) SELECT id,revision+1,?,?,?,? FROM reports WHERE id=? AND revision=? AND created>=?',now,state,note,user.player,id,revision,cutoff),
        stmt('UPDATE reports SET revision=revision+1,state=?,updated=? WHERE id=? AND revision=? AND created>=?',state,now,id,revision,cutoff)
      ])
      check(result[1].meta.changes,409)
      return reply({ok:true})
    }
    check(photo||op==='detail',404)
    const r = await first('SELECT id,state,revision,created,updated,version,payload,folder,images FROM reports WHERE id=? AND created>=?',id,cutoff)
    check(r,404)
    const expired = now>=r.created+30*day
    if(photo) {
      check(!expired && Number(photo[2])<r.images,404)
      const name = r.folder+photo[2]
      const obj = await files.get(name)
      check(obj,404)
      const bytes = await unseal(name,new Uint8Array(await obj.arrayBuffer()))
      return new Response(bytes,{headers:{...headers,'Content-Type':'image/jpeg','Content-Disposition':'inline; filename="screen.jpg"'}})
    }
    const {payload,folder,...meta} = r
    const history = await rows('SELECT revision,stamp,state,message FROM progress WHERE report=? ORDER BY revision DESC LIMIT 100',id)
    for (const h of history) h.message = await unpack(id+':reply:'+h.revision,h.message)
    const data = await unpack(id+':body',payload)
    if(token) delete data.email
    return reply({...meta,...data,history,expired})
  } catch(e) {
    const status = typeof e==='number'?e:503
    return reply({error:status},status)
  }
}

