const $=id=>document.getElementById(id)
const view=document.body.dataset.view
const receipt=location.hash.slice(1)
if(location.hash) history.replaceState(null,'',location.pathname)
const states={new:'已收到',working:'处理中',waiting:'待补充',resolved:'已解决',closed:'已关闭'}
const date=t=>new Date(t).toLocaleString('zh-CN',{hour12:false})
function node(tag,text='') {
  const el=document.createElement(tag)
  el.textContent=text
  return el
}
function action(el,fn) {
  el.onclick=async()=>{
    el.disabled=true
    const notice=$('detail')?.open?$('error'):$('notice')
    notice.textContent=''
    try { await fn() } catch(e) { notice.textContent=e.message }
    finally { el.disabled=false }
  }
}
const click=(id,fn)=>action($(id),fn)
async function post(op,data={},group='feedback') {
  const res=await fetch('/api/'+group+'/'+op,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data),redirect:'error',cache:'no-store'})
  if(!res.ok && op==='grant') {
    throw Error(({403:'只有项目所有者可以添加成员，请检查登录账号。',404:'找不到这个 GitHub 用户。',409:'项目所有者已经有管理权限，无需添加。',422:'请输入 GitHub 个人用户名、@用户名或个人主页链接。',502:'GitHub 用户查询暂时不可用，请稍后重试。'})[res.status]||'添加失败，请检查网络连接并重新登录。')
  }
  if(!res.ok) throw Error(({403:'此 GitHub 账号未获授权，或登录已过期。',404:'未找到记录，请核对链接或账号。',409:'信息已更新，请刷新后重试。',429:'请求过于频繁，请稍后再试。'})[res.status]||'请求未完成，请稍后重试。')
  return res.json()
}
function timeline(el,item) {
  el.replaceChildren()
  for(const h of [...item.history,{stamp:item.created,state:'new'}]) {
    const row=node('article')
    row.append(node('b',states[h.state]),node('time',date(h.stamp)),node('p',h.message||''))
    el.append(row)
  }
}
if(view==='track') {
  click('track',async()=>{
    $('result').hidden=true
    const code=$('link').value.trim().split('#').at(-1)
    if(!/^[a-f0-9]{32}\.[a-f0-9]{64}$/.test(code)) throw Error('请粘贴完整的私密查询链接。')
    const [id,key]=code.split('.')
    const r=await post('status',{id,key})
    $('current').textContent=states[r.state]
    $('number').textContent='#'+id
    timeline($('timeline'),r)
    $('result').hidden=false
  })
  $('link').onkeydown=e=>{if(e.key==='Enter') $('track').click()}
  if(receipt) { $('link').value=receipt; $('track').click() }
}
if(view==='login') {
  click('signin',async()=>{
    const login=await post('login',{},'race')
    $('pair').hidden=false
    $('code').textContent=login.code
    let wait=login.interval+1
    const expire=Date.now()+login.expires*1000
    try {
      while(Date.now()<expire) {
        await new Promise(resolve=>setTimeout(resolve,wait*1000))
        const p=await post('poll',{pair:login.pair},'race')
        if(!p.pending) { await post('me'); location.replace('/feedback/admin/'); return }
        wait=p.interval||wait
      }
      throw Error('授权码已过期，请重新登录。')
    } finally { $('pair').hidden=true }
  })
}
async function admin() {
  const me=await post('me')
  $('account').textContent='@'+me.login
  click('logout',async()=>{await post('logout',{},'race');location.replace('/feedback/')})
  if(me.owner) {
    $('allow').hidden=false
    for(const m of me.admins) {
      const row=node('div'),remove=node('button','移除')
      row.className='line'
      action(remove,async()=>{if(confirm('移除 @'+m.login+' 并撤销其 CLI 凭证？')){await post('remove',{uid:m.github_id});row.remove()}})
      row.append(node('b','@'+m.login+' · '+m.github_id),remove)
      $('members').append(row)
    }
    click('grant',async()=>{
      const raw=$('username').value.trim()
      const login=/^(?:@|(?:https:\/\/)?github\.com\/)?([a-z0-9-]{1,39})\/?$/i.exec(raw)?.[1]
      if(!login || login.startsWith('-') || login.endsWith('-') || login.includes('--')) throw Error('请输入 GitHub 个人用户名、@用户名或个人主页链接。')
      if(login && confirm('允许 @'+login+' 查看全部用户反馈和附件？')){await post('grant',{login}); location.reload()}
    })
  }
  const keyStatus=$('keyStatus')
  function downloadFile(name,blob) {
    const a=node('a')
    a.download=name
    a.href=URL.createObjectURL(blob)
    document.body.append(a)
    try {a.click()} finally {a.remove();setTimeout(()=>URL.revokeObjectURL(a.href),30000)}
  }
  click('downloadCli',async()=>{
    const res=await fetch('/feedback/admin/cli.mjs',{redirect:'error',cache:'no-store'})
    const file=await res.blob()
    if(!res.ok || !(await file.slice(0,60).text()).startsWith('// Local stdio only.')) {
      keyStatus.textContent='下载失败，请刷新并重新登录。'
      return
    }
    downloadFile('cli.mjs',file.slice(0,file.size,'application/octet-stream'))
  })
  async function manageKey(button,task) {
    const other=$(button==='issue'?'revoke':'issue')
    other.disabled=true
    keyStatus.textContent=''
    try {await task()} catch(e) {keyStatus.textContent=e.message}
    finally {other.disabled=false}
  }
  click('issue',()=>manageKey('issue',async()=>{
    if(!confirm('生成新的只读密钥文件？之前签发的 CLI 密钥会立即失效。'))return
    const {secret,expires}=await post('token')
    if(!/^[a-f0-9]{64}$/.test(secret)||!Number.isSafeInteger(expires))throw Error('签发结果不完整，请重新生成。')
    const json=JSON.stringify({format:'nekodrop-feedback-v1',token:secret,expires})
    downloadFile('nekodrop-feedback.key.json',new Blob([json],{type:'application/json'}))
    keyStatus.textContent='已签发，有效至 '+date(expires)+'。请在浏览器下载列表中确认文件名。'
  }))
  click('revoke',()=>manageKey('revoke',async()=>{
    if(!confirm('撤销本账号当前的 CLI 密钥？'))return
    await post('revoke')
    keyStatus.textContent='密钥已撤销，已下载的副本也已失效。'
  }))
  const choices={'':'全部',...states}
  let state='',items=[],current,serial=0,more=false
  const filtered=()=>{
    const term=$('search').value.trim().toLowerCase()
    return items.filter(r=>(r.id+' '+r.label+' '+r.version).toLowerCase().includes(term))
  }
  function render() {
    const list=$('reports')
    list.replaceChildren()
    for(const r of filtered()) {
      const button=node('button')
      button.append(node('span',states[r.state]),node('b',r.label),node('code','v'+r.version),node('time',date(r.created)))
      action(button,()=>show(r.id))
      list.append(button)
    }
    if(!list.childElementCount)list.append(node('p','没有符合条件的反馈。'))
    $('more').hidden=!more
  }
  async function load(reset=true) {
    const n=++serial
    const last=reset?null:items.at(-1)
    const r=await post('list',{state,before:last?{created:last.created,id:last.id}:null})
    if(n!==serial)return
    items=reset?r.items:items.concat(r.items)
    more=r.more
    const counts={'':0}
    for(const c of r.counts){counts[c.state]=c.total;counts['']+=c.total}
    $('counts').replaceChildren()
    for(const [id,label] of Object.entries(choices)) {
      const b=node('button',label)
      b.setAttribute('aria-pressed',String(state===id))
      b.append(node('strong',counts[id]||0))
      action(b,async()=>{state=id; await load()})
      $('counts').append(b)
    }
    render()
  }
  for(const [id,label] of Object.entries(states)) $('state').add(new Option(label,id))
  async function show(id) {
    const r=await post('detail',{id})
    current=r
    $('ticket').textContent='#'+id+' · v'+r.version
    const info=$('info')
    info.replaceChildren()
    r.fields.forEach((s,i)=>{if(s)info.append(node('h3',['问题描述','复现步骤 / 设备','预期结果 / 备注'][i]),node('p',s))})
    if(r.email) info.append(node('h3','联系邮箱 · 仅维护者可见'),node('p',r.email))
    if(r.expired && r.images) info.append(node('p','截图已过期。'))
    else for(let i=0;i<r.images;i++){
      const a=node('a'), img=node('img')
      img.src=a.href='/api/feedback/image/'+id+'/'+i
      img.alt='截图 '+(i+1)
      a.target='_blank';a.rel='noopener noreferrer';a.append(img);info.append(a)
    }
    const logs=node('details')
    logs.append(node('summary','查看诊断记录'),node('pre',JSON.stringify(r.logs,null,2)))
    info.append(logs)
    $('state').value=r.state
    $('message').value=$('error').textContent=''
    timeline($('history'),r)
    $('detail').showModal()
    $('detail').scrollTop=0
  }
  click('save',async()=>{
    await post('update',{id:current.id,revision:current.revision,state:$('state').value,message:$('message').value})
    $('detail').close()
    await load()
  })
  click('close',()=>$('detail').close())
  click('refresh',()=>load())
  click('more',()=>load(false))
  $('search').oninput=render
  click('export',async()=>{
    const {workbook}=await import('./excel.js')
    while(more) await load(false)
    const blob=workbook([['编号','状态','描述摘要','版本','截图数','提交时间','更新时间'],...filtered().map(r=>[r.id,states[r.state],r.label,r.version,r.images,date(r.created),date(r.updated)])])
    const a=node('a')
    a.download='NekoDrop-'+new Date().toISOString().slice(0,10)+'.xlsx'
    a.href=URL.createObjectURL(blob)
    a.click()
    setTimeout(()=>URL.revokeObjectURL(a.href),5000)
  })
  await load()
}
if(view==='admin') admin().catch(e=>{$('notice').textContent=e.message})

