# one-off edits: the build applies them to the sources, then deletes this file
def edit(name, pairs):
    s = open(name, encoding='utf-8').read()
    for a, b in pairs:
        assert a in s, name + ': ' + a
        s = s.replace(a, b, 1)
    open(name, 'w', encoding='utf-8').write(s)
edit('lib.rs',[(
"""                let lod = if (a - cx).hypot(b - cz) < 34.0 { 0 } else if k < 2 { 5 } else { 3 };
                self.inst[k + lod].extend_from_slice(&[a, y - 0.2, b, s]);
""","""                // both detail levels overlap in a band, so the page can fade between them
                let d = (a - cx).hypot(b - cz);
                if d < 46.0 { self.inst[k].extend_from_slice(&[a, y - 0.2, b, s]); }
                if d >= 19.0 { self.inst[k + if k < 2 { 5 } else { 3 }].extend_from_slice(&[a, y - 0.2, b, s]); }
""")])
edit('page.html',[
# smooth model fade
("uniform vec3 RT,UP,FW;out vec3 v,k;","uniform vec3 RT,UP,FW;uniform vec2 PP;out float fd;out vec3 v,k;"),
("void main(){k=c;m=q;h=p.y;","void main(){k=c;m=q;h=p.y;fd=distance(o.xz,PP);"),
("out vec4 f;\n","out vec4 f;in float fd;uniform int LD;\n"),
("if(Z==2.&&v.y<7.95)discard;\n","if(Z==2.&&v.y<7.95)discard;\nif(LD>0){float t=smoothstep(28.,36.,fd),n=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.0058))));if(LD==1?n<t:n>=t)discard;}\n"),
("g.bindVertexArray(m.v);g.drawArraysInstanced(4,0,m.n,m.c)});\n","g.uniform1i(u('LD'),[0,1,7,8,9].includes(i)?1:[5,6,10,11,12].includes(i)?2:0);g.bindVertexArray(m.v);g.drawArraysInstanced(4,0,m.n,m.c)});g.uniform1i(u('LD'),0);\n"),
("g.uniform1f(u('R'),0);g.uniform3f(u('L'),0,0,0);\ng.vertexAttrib4f","g.uniform1f(u('R'),0);g.uniform3f(u('L'),0,0,0);g.uniform2f(u('PP'),PX,PZ);\ng.vertexAttrib4f"),
("function world(P,pass,items){","let PX=0,PZ=0;\nfunction world(P,pass,items){"),
("map(o[27],o[29],","PX=o[27];PZ=o[29];map(o[27],o[29],"),
# minimap: full land image, scrolled so the player stays centred
("BG.width=258;BG.height=180;","BG.width=258;BG.height=258;"),
("const sy=row=>(row-19.5)*2;","const sy=row=>row*2,S=1.34;"),
("bc.fillRect(0,0,258,180);const Y","bc.fillRect(0,0,258,258);const Y"),
("function map(ex,ez,yaw,found,T){mc.drawImage(BG,0,0);const raw=(x,z)=>[(x-x0)/.75,sy((z-z0)/1.5)],",
 "function map(ex,ez,yaw,found,T){const px=(ex-x0)/.75,pz=sy((ez-z0)/1.5);mc.fillStyle='#0d1c18';mc.fillRect(0,0,258,180);mc.drawImage(BG,129-px*S,90-pz*S,258*S,258*S);const raw=(x,z)=>[129+((x-x0)/.75-px)*S,90+(sy((z-z0)/1.5)-pz)*S],"),
])
