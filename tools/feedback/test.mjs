import {DatabaseSync} from 'node:sqlite'
import {readFileSync,writeFileSync} from 'node:fs'
import {createHash,randomBytes} from 'node:crypto'
import assert from 'node:assert/strict'
import {workbook} from './public/excel.js'
import {spawnSync} from 'node:child_process'
import {feedbackAPI} from './test-worker.mjs'

const sql=new DatabaseSync(':memory:')
sql.exec(readFileSync('schema.sql','utf8'))
const db={
  prepare(query){return {bind(...args){
    const s=sql.prepare(query)
    return {first:()=>s.get(...args),all:()=>({results:s.all(...args)}),run:()=>({meta:s.run(...args)})}
  }}},
  async batch(list){sql.exec('BEGIN');try{const out=list.map(s=>s.run());sql.exec('COMMIT');return out}catch(e){sql.exec('ROLLBACK');throw e}}
}
const blobs=new Map(),sessions=new Map()
const env={BUG_KEY_V1:randomBytes(32).toString('base64'),BUG_DB:db,
  BUG_FILES:{put:(k,v)=>blobs.set(k,v),delete:ks=>ks.forEach(k=>blobs.delete(k)),get:k=>({arrayBuffer:()=>blobs.get(k).buffer})},
  INSTALLERS:{get:k=>sessions.has(k)?{json:()=>sessions.get(k)}:null},
  ASSETS:{fetch:r=>new Response(r.url)}}
const ctx={waitUntil(){}}
const hash=s=>createHash('sha256').update(s).digest('hex')
const origin='https://nekodrop.studiozhe.com'
const call=(op,body={},headers={},method='POST')=>feedbackAPI(new Request(origin+(op.startsWith('/')?op:'/api/feedback/'+op),
  {method,headers:{'Content-Type':'application/json',...headers},body:method==='GET'?undefined:JSON.stringify(body)}),env,ctx)
function session(uid,key=''){
  const tok=hash('test'+uid+key)
  sessions.set('race/v1/session/'+hash(tok),{login:'fixture',key,player:hash('race/v1/'+uid).slice(0,20),expires:Date.now()+100000})
  return {Cookie:'__Host-ndrace='+tok,Origin:origin}
}
const owner=session(166991689),member=session(97)
const id='b'.repeat(32),key='a'.repeat(64)
const report={id,key,fields:['=UNTRUSTED <tag>'],email:'contact@example.invalid',logs:{schema:1,version:'3.6.5',unix_ms:Date.now(),log_window:{events:1},recent_diagnostics:[],log_entries:['private event'],system:{windows:{arch:'x86_64'}}},images:[btoa('\xff\xd8\xffabc\xff\xd9')]}
const status=async(p,n)=>assert.equal((await p).status,n)
await status(call('list'),403)
await status(call('token',{},session(166991689,'native')),403)
await status(call('list',{},member),403)
await status(call('list',{},{...owner,Origin:'https://other.example'}),403)
await status(call('mcp',{},owner),404)
assert.match(await (await call('/feedback/admin/',{},{},'GET')).text(),/login/)
assert.match(await (await call('/feedback/admin/',{},owner,'GET')).text(),/admin/)
await status(call('submit',{...report,images:['a']}),400)
await status(call('submit',{...report,logs:null}),400)
await status(call('submit',{...report,logs:{schema:1,version:'3.6.5'}}),400)
await status(call('submit',{...report,fields:['too short']}),400)
await status(call('submit',{...report,fields:['字'.repeat(201)]}),400)
await status(call('submit',{...report,email:'not-an-email'}),400)
await status(call('submit',{...report,images:Array(5).fill(report.images[0])}),400)
await status(call('submit',report),200)
await status(call('submit',report),200)
const alt=(path,body)=>feedbackAPI(new Request('https://nekodrop-studiozhe.pages.dev'+path,{
  method:'POST',headers:{...owner,Origin:'https://nekodrop-studiozhe.pages.dev','Content-Type':'application/json'},body:JSON.stringify(body)
}),env,ctx)
await status(alt('/api/feedback/submit',report),200)
await status(alt('/api/feedback/status',{id,key}),200)
await status(alt('/api/feedback/list',{}),404)
await status(alt('/feedback/admin/',{}),404)
assert.equal(blobs.size,1)
assert.ok(!Buffer.from([...blobs.values()][0]).includes(Buffer.from([255,216,255,97,98,99])))
const stored=JSON.stringify(sql.prepare('SELECT * FROM reports').get())
for(const secret of ['UNTRUSTED','private event',report.email,key])assert.ok(!stored.includes(secret))
await status(call('status',{id,key:'c'.repeat(64)}),404)
const update={id,state:'working',revision:0,message:'已复现'}
await status(call('update',update,owner),200)
await status(call('update',update,owner),409)
const tracked=await (await call('status',{id,key})).json()
assert.equal(tracked.history[0].message,update.message)
assert.deepEqual(Object.keys(tracked).sort(),['created','history','id','state','updated'])
assert.equal((await (await call('list',{},owner)).json()).items[0].label,report.fields[0])
assert.equal((await (await call('detail',{id},owner)).json()).email,report.email)
const image='image/'+id+'/0'
await status(call(image,{},{},'GET'),403)
assert.equal(Buffer.from(await (await call(image,{},owner,'GET')).arrayBuffer()).toString('base64'),report.images[0])
global.fetch=async()=>Response.json({id:97,type:'User',login:'fixture'})
for(const login of ['@fixture',' @Fixture ','fixture','https://github.com/fixture/','github.com/FIXTURE']) {
  await status(call('grant',{login},owner),200)
}
assert.equal((await (await call('me',{},owner)).json()).admins.length,1)
for(const login of ['@','@@fixture','https://example.com/fixture','https://github.com/fixture/repo','@bad name']) {
  await status(call('grant',{login},owner),422)
}
global.fetch=async()=>Response.json({id:166991689,type:'User',login:'owner'})
await status(call('grant',{login:'@owner'},owner),409)
global.fetch=async()=>new Response(null,{status:404})
await status(call('grant',{login:'@gone'},owner),404)
global.fetch=async()=>new Response(null,{status:403})
await status(call('grant',{login:'@limited'},owner),502)
const profile='<head><meta property="og:type" content="profile"><meta property="og:url" content="https://github.com/fixture"><meta property="profile:username" content="fixture"><meta name="octolytics-dimension-user_login" content="fixture"><meta name="octolytics-dimension-user_id" content="97"></head>'
const html=s=>new Response(s,{headers:{'Content-Type':'text/html; charset=utf-8'}})
for(const failure of [403,429,503,0]){
  global.fetch=async url=>{
    if(url==='https://api.github.com/users/Fixture'){
      if(!failure)throw Error('offline')
      return new Response(null,{status:failure})
    }
    assert.equal(url,'https://github.com/Fixture')
    return html(profile)
  }
  await status(call('grant',{login:'@Fixture',uid:'123'},owner),200)
  assert.equal((await (await call('me',{},owner)).json()).admins[0].github_id,'97')
}
global.fetch=async url=>url.startsWith('https://api.github.com/')?new Response(null,{status:403}):html(profile)
await status(call('grant',{login:'another'},owner),502)
global.fetch=async()=>new Response(null,{status:302})
await status(call('grant',{login:'redirect'},owner),502)
await status(call('grant',{login:'fixture'},member),403)
const t=await (await call('token',{},member)).json()
const auth={Authorization:'Bearer '+t.secret}
await status(call('update',update,auth),403)
assert.deepEqual((await (await call('detail',{id},auth)).json()).logs,report.logs)
assert.equal((await (await call('detail',{id},auth)).json()).email,undefined)
await status(call('remove',{uid:'97'},owner),200)
await status(call('detail',{id},auth),403)
await status(call('list',{},member),403)
const four={...report,id:'d'.repeat(32),email:'',images:Array(4).fill(report.images[0])}
await status(call('submit',four),200)
await status(call('image/'+four.id+'/3',{},owner,'GET'),200)
sql.exec('UPDATE reports SET created=0')
await status(call('status',{id,key}),404)
await status(call(image,{},owner,'GET'),404)
const cli=spawnSync(process.execPath,['cli.mjs'],{input:'{"jsonrpc":"2.0","id":1,"method":"tools/list"}\n',encoding:'utf8'})
assert.equal(JSON.parse(cli.stdout).result.tools.length,2)
writeFileSync('book.xlsx',Buffer.from(await workbook([report.fields]).arrayBuffer()))
console.log('Feedback storage, encryption, status isolation, expiry, GitHub roles, CLI revocation and MCP checks passed.')

