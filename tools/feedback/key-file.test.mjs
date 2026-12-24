import {strict as assert} from 'node:assert'
import {mkdtempSync,writeFileSync,rmSync} from 'node:fs'
import {join} from 'node:path'
import {tmpdir} from 'node:os'
import {spawnSync} from 'node:child_process'

const folder=mkdtempSync(join(tmpdir(),'feedback-key-'))
const path=join(folder,'只读 key.json')
const fixture={format:'nekodrop-feedback-v1',token:'a'.repeat(64),expires:Date.now()+60000}
const mock='data:text/javascript,'+encodeURIComponent(
  "globalThis.fetch=async (url,opts)=>{"+
  "if(!url.startsWith('https://nekodrop.studiozhe.com/api/feedback/') || opts.headers.Authorization!=='Bearer '+'a'.repeat(64) || opts.redirect!=='error' || opts.body.includes('keyFile')) throw Error('invalid request');"+
  "return Response.json({ok:true,op:url.split('/').pop()})}")
function invoke(args,env={},input=''){
  const r=spawnSync(process.execPath,['--import',mock,'public/admin/cli.mjs',...args],{input,encoding:'utf8',env:{...process.env,NEKODROP_FEEDBACK_TOKEN:'',NEKODROP_FEEDBACK_KEY_FILE:'',...env}})
  assert.ok(!(r.stdout+r.stderr).includes(fixture.token))
  return r
}
try {
  writeFileSync(path,JSON.stringify(fixture),{mode:0o600})
  assert.equal(JSON.parse(invoke(['--key-file',path,'list']).stdout).op,'list')
  assert.equal(JSON.parse(invoke(['detail','1'.repeat(32),'--key-file',path]).stdout).op,'detail')
  assert.equal(JSON.parse(invoke(['list'],{NEKODROP_FEEDBACK_TOKEN:fixture.token}).stdout).op,'list')
  const query=JSON.stringify({jsonrpc:'2.0',id:1,method:'tools/call',params:{name:'feedback_list',arguments:{keyFile:'/ignore'}}})+'\n'
  const rpc=JSON.parse(invoke([],{NEKODROP_FEEDBACK_KEY_FILE:path},query).stdout)
  assert.equal(JSON.parse(rpc.result.content[0].text).op,'list')
  for(const data of ['{'+fixture.token,JSON.stringify({...fixture,expires:0}),JSON.stringify({...fixture,format:'other'})]){
    writeFileSync(path,data)
    assert.equal(invoke(['list','--key-file',path],{NEKODROP_FEEDBACK_TOKEN:fixture.token}).status,1)
    assert.equal(JSON.parse(invoke(['--key-file',path],{},query).stdout).result.isError,true)
  }
  assert.equal(invoke(['list','--key-file',join(folder,'absent')]).status,1)
  console.log('Downloaded CLI, key file, stdio, env compatibility, expiration, malformed files and redaction passed.')
} finally {rmSync(folder,{recursive:true,force:true})}

