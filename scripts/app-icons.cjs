/* Run with Node.js and @resvg/resvg-js. The same vector supplies the desktop, Dock and installer. */
const fs = require('node:fs');
const { Resvg } = require('@resvg/resvg-js');
process.chdir(require('node:path').join(__dirname, '..'));
const svg = fs.readFileSync('assets/maille.svg', 'utf8');
const write = fs.writeFileSync;
const render = (size, source = svg) =>
  new Resvg(source, { fitTo: { mode: 'width', value: size } }).render().asPng();
const dark = svg.replace('#147dfa','#308aff').replace('#50d5ff','#96e8ff').replace('#003395','#052771');
for (const [suffix, source] of [['',svg],['-dark',dark]]) {
  for (const size of [36,56,96,192])
    write('assets/app-icon'+suffix+(size===192?'':'-'+size)+'.png',render(size,source));
  write('assets/app-icons/maille'+(suffix||'-light')+'.png',render(512,source));
  write('.github/assets/icon'+(suffix||'-light')+'.png',render(512,source));
}
write('.github/assets/app-icon-512.png',render(512));
for (const n of [16,32,48,64,128,256,512])
  write('linux/icons/'+n+'x'+n+'/io.github.murathalacoglu_eng.maille.png',render(n));
const sizes=[16,20,24,32,40,48,64,96,128,256], frames=sizes.map(n=>render(n));
const header=Buffer.alloc(6+sizes.length*16);
header.writeUInt16LE(1,2);
header.writeUInt16LE(sizes.length,4);
let offset=header.length;
frames.forEach((png,i)=>{
  const row=6+16*i;
  header[row]=header[row+1]=sizes[i]%256;
  header.writeUInt16LE(1,row+4);
  header.writeUInt16LE(32,row+6);
  header.writeUInt32LE(png.length,row+8);
  header.writeUInt32LE(offset,row+12);
  offset+=png.length;
});
write('assets/windows/maille.ico',Buffer.concat([header,...frames]));
const mac='assets/AppIcon.icon/';
write(mac+'Assets/maille.png',render(1024,svg.replace('0 0 512 512','-45 -45 602 602')));
write(mac+'icon.json', JSON.stringify({
 'fill-specializations':[{value:{solid:'srgb:0.96,0.98,1.0,1.0'}},{appearance:'dark',value:{solid:'srgb:0.03,0.08,0.19,1.0'}}],
 groups:[{name:'Maille',layers:[{name:'Maille','image-name':'maille.png',glass:false}]}],
 'supported-platforms':{squares:'shared'}
},null,2)+'\n');
for (const suffix of ['', '-dark'])
  fs.copyFileSync('assets/app-icon'+suffix+'.png','core/assets/app-icon'+suffix+'.png');
// Colorways offered in Settings. Keep the envelope silhouette and text legible.
const palettes = {
  daybreak:['ffba55','ff7544','b92f50'], borealis:['4eeac6','007baf','28307d'],
  ember:['ff9855','de3830','8b1428'], tide:['46ddef','06749a','064968'],
  graphite:['a4b2c5','536275','1c2738'], paper:['eddaba','978776','4b403a'],
  'full-moon':['cbe4ff','576daf','212950'], synthwave:['fd62e8','7742d7','320972'],
  sakura:['ffb6cf','dd5487','8c214e'], spectrum:['42efe1','6864ff','b32995'],
  luxe:['f4c96c','816236','232232'], 'blue-moon':['89aeff','355cc7','0b2460'],
  'lunar-tide':['59e8b5','277383','242157'], starlight:['ba9aff','7145dd','26195f'],
};
for (const [name,[light,mid,deep]] of Object.entries(palettes)) {
  const source = svg.replace(/#([a-f\d]{6})/gi, (_,h) => {
    const value = parseInt(h,16);
    const key = ((value >> 16) * .25 + ((value >> 8)&255)*.55 + (value&255)*.2)/255;
    const scale = Math.min(1,key*1.32)*2;
    const from = scale<1 ? deep : mid, to = scale<1 ? mid : light;
    return '#'+[0,2,4].map(i=>{
      const a=parseInt(from.slice(i,i+2),16), b=parseInt(to.slice(i,i+2),16);
      return Math.round(a+(b-a)*(scale<1?scale:scale-1)).toString(16).padStart(2,'0');
    }).join('');
  });
  write('assets/app-icons/'+name+'.png',render(512,source));
}
write('assets/tray-macos.png',render(44,'<svg xmlns="http://www.w3.org/2000/svg" width="44" height="44" viewBox="0 0 44 44"><path stroke="black" fill="none" stroke-width="3.5" stroke-linejoin="round" d="M6 8H38Q41 8 41 11V33Q41 36 38 36H6Q3 36 3 33V11Q3 8 6 8ZM4 10L22 24 40 10"/></svg>'));
