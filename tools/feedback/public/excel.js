// Minimal OOXML workbook, ZIP store. User text is always inlineStr, never a formula.
export function workbook(rows) {
  const enc = new TextEncoder()
  const bytes = s=>enc.encode(s)
  const word = n=>[n&255,n>>>8&255], long=n=>[...word(n),...word(n>>>16)]
  function crc(data) {
    let n=-1
    for(const b of data){
      n^=b
      for(let i=0;i<8;i++) n=(n>>>1)^((n&1)?0xedb88320:0)
    }
    return ~n
  }
  const local=[],dir=[]
  let off=0,len=0
  function add(name,text) {
    const a=bytes(name), b=bytes(text)
    const meta=[20,0,0,0,0,0,0,0,33,0,...long(crc(b)),...long(b.length),...long(b.length),...word(a.length),0,0]
    const file=Uint8Array.from([80,75,3,4,...meta,...a])
    const entry=Uint8Array.from([80,75,1,2,20,0,...meta,...Array(10).fill(0),...long(off),...a])
    local.push(file,b); dir.push(entry); len+=entry.length; off+=file.length+b.length
  }
  const root='http://schemas.openxmlformats.org/', sheet=root+'spreadsheetml/2006/main', rel=root+'officeDocument/2006/relationships'
  const link=(type,path)=>'<Relationships xmlns="'+root+'package/2006/relationships"><Relationship Id="rId1" Type="'+rel+'/'+type+'" Target="'+path+'"/></Relationships>'
  add('[Content_Types].xml','<Types xmlns="'+root+'package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>')
  add('_rels/.rels',link('officeDocument','xl/workbook.xml'))
  add('xl/workbook.xml','<workbook xmlns="'+sheet+'" xmlns:r="'+rel+'"><sheets><sheet name="反馈" sheetId="1" r:id="rId1"/></sheets></workbook>')
  add('xl/_rels/workbook.xml.rels',link('worksheet','worksheets/sheet1.xml'))
  const escape=s=>String(s).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\ufffe\uffff]/g,'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
  add('xl/worksheets/sheet1.xml','<worksheet xmlns="'+sheet+'"><cols><col min="1" max="7" width="25" customWidth="1"/></cols><sheetData>'+rows.map((row,i)=>'<row r="'+(i+1)+'">'+row.map((v,j)=>'<c r="'+String.fromCharCode(65+j)+(i+1)+'" t="inlineStr"><is><t xml:space="preserve">'+escape(v)+'</t></is></c>').join('')+'</row>').join('')+'</sheetData></worksheet>')
  const end=Uint8Array.from([80,75,5,6,0,0,0,0,...word(dir.length),...word(dir.length),...long(len),...long(off),0,0])
  return new Blob([...local,...dir,end],{type:'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'})
}

