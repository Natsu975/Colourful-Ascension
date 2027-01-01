"""Statua di pietra da un modello gia' generato: blender -b --python statua.py -- MODELLO.glb USCITA [flver=statua del gioco] [alta=5.8]"""
import bpy,sys,os,math,numpy as np
from mathutils import Vector
A=sys.argv[sys.argv.index('--')+1:];M,U=A[:2];K=dict(a.split('=',1) for a in A[2:]);H=float(K.get('alta',5.8))
bpy.ops.wm.read_factory_settings(use_empty=True);bpy.ops.import_scene.gltf(filepath=M)
o=next(x for x in bpy.data.objects if x.type=='MESH');o.name='Drago di pietra'
for x in list(bpy.data.objects):
    if x is not o:bpy.data.objects.remove(x)
me=o.data;n=len(me.vertices);p=np.empty(n*3,'f4');me.vertices.foreach_get('co',p);p=p.reshape(-1,3);p=p@np.array(o.matrix_world)[:3,:3].T;o.matrix_world.identity()
z=int(np.argmax(np.ptp(p,0)));assert z==2,'non e in piedi'
alto_base=.31*H;s=(H-alto_base)/np.ptp(p[:,2]);c=(p.max(0)+p.min(0))/2;p[:,:2]-=c[:2];p[:,2]-=p[:,2].min();p*=s
piedi=p[p[:,2]<.06*(H-alto_base)];cx=(piedi[:,:2].max(0)+piedi[:,:2].min(0))/2;p[:,:2]-=cx;r=float(np.abs(piedi[:,:2]-cx).max())*1.10
p[:,2]+=alto_base-.012*H
me.vertices.foreach_set('co',p.ravel());me.update()
def cavita(me,giri):
    """+1 spigolo sporgente, -1 incavo: curvatura media, liscia"""
    n=len(me.vertices);p=np.empty(n*3,'f4');me.vertices.foreach_get('co',p);p=p.reshape(-1,3);N=np.empty(n*3,'f4');me.vertex_normals.foreach_get('vector',N);N=N.reshape(-1,3)
    e=np.empty(len(me.edges)*2,'i4');me.edges.foreach_get('vertices',e);e=e.reshape(-1,2);g=np.bincount(e.ravel(),minlength=n).clip(1)
    def media(v):
        t=np.zeros_like(v)
        for k in range(v.shape[1]):t[:,k]=np.bincount(e[:,0],v[e[:,1],k],n)+np.bincount(e[:,1],v[e[:,0],k],n)
        return t/g[:,None]
    q=p.copy()
    for _ in range(giri):q=media(q)
    d=((p-q)*N).sum(1)[:,None]
    for _ in range(max(2,giri//6)):d=media(d)
    d=d[:,0];return np.clip(d/(np.percentile(np.abs(d),92)+1e-9),-1,1)
def dip(me,f,g):
    a,b=cavita(me,f),cavita(me,g);w=np.zeros((len(me.vertices),4),'f4');w[:,0]=a*.5+.5;w[:,1]=b*.5+.5;w[:,3]=1
    (me.color_attributes.get('cavita') or me.color_attributes.new('cavita','FLOAT_COLOR','POINT')).data.foreach_set('color',w.ravel())
dip(me,6,60)
# basamento quadrato: profilo a cornici, da sotto in su (mezza larghezza, altezza)
L=max(r,.13*H)/1.12;P=[(1.42,0),(1.42,.09),(1.39,.10),(1.27,.10),(1.27,.18),(1.24,.19),(1.13,.19),(1.13,.22),(1.07,.27),(1.02,.29),(1,.31),(1,.79),(1.02,.81),(1.05,.82),(1.09,.86),(1.18,.90),(1.20,.91),(1.27,.92),(1.27,.99),(1.25,1.0)]
v=[];f=[];Q=24
for a,h in P:
    for k in range(4*Q):
        l,t=divmod(k,Q);t=-1+2*t/Q;x,y=[(t,-1),(1,t),(-t,1),(-1,-t)][l];v.append((x*a*L,y*a*L,h*alto_base))
R=4*Q
for i in range(len(P)-1):
    for k in range(R):f.append((i*R+k,i*R+(k+1)%R,(i+1)*R+(k+1)%R,(i+1)*R+k))
f.append(tuple(range(R-1,-1,-1)));f.append(tuple((len(P)-1)*R+k for k in range(R)))
mb=bpy.data.meshes.new('Basamento');mb.from_pydata(v,[],f);b=bpy.data.objects.new('Basamento',mb);bpy.context.collection.objects.link(b)
# pannello incassato sui quattro lati e testa del drago in bassorilievo davanti
def scatola(x0,x1,z0,z1,y0,y1,giro):
    bpy.ops.mesh.primitive_cube_add(size=1);k=bpy.context.object;k.data.transform(__import__('mathutils').Matrix.Translation(((x0+x1)/2,(y0+y1)/2,(z0+z1)/2))@__import__('mathutils').Matrix.Diagonal((x1-x0,y1-y0,z1-z0,1)));k.data.transform(__import__('mathutils').Matrix.Rotation(giro*math.pi/2,4,'Z'));return k
za,zb=.355*alto_base,.745*alto_base
for g in range(4):
    k=scatola(-.80*L,.80*L,za,zb,-1.2*L,-.945*L,g);m=b.modifiers.new('B','BOOLEAN');m.operation='DIFFERENCE';m.object=k;bpy.context.view_layer.objects.active=b;bpy.ops.object.modifier_apply(modifier='B');bpy.data.objects.remove(k)
T=np.empty(len(me.polygons)*3,'i4');me.polygons.foreach_get('vertices',T);T=T.reshape(-1,3);zt=p[:,2].max();coll=zt-.215*(H-alto_base)
xm=np.abs(p[:,0]-p[p[:,2]>zt-.1*(H-alto_base)][:,0].mean())<.115*(H-alto_base);ok=(p[:,2]>coll)&xm;t=T[ok[T].all(1)];us,inv=np.unique(t,return_inverse=True);e=p[us].copy();inv=inv.reshape(-1,3)
_,sal=np.unique(np.round(e/(H*1e-5)).astype('i8'),axis=0,return_inverse=True);sal=sal.ravel();gi=sal[inv];et=np.arange(sal.max()+1)   # vertici doppi uniti; solo il pezzo piu' grande: via le schegge
while True:
    m=et[gi].min(1);nv=et.copy();[np.minimum.at(nv,gi[:,k],m) for k in range(3)];nv=nv[nv]
    if (nv==et).all():break
    et=nv
et=et[sal]
pz,quanti=np.unique(et,return_counts=True);tv=et==pz[quanti.argmax()];print('stemma: vertici tenuti',int(tv.sum()),'di',len(tv));inv=(np.cumsum(tv)-1)[inv[tv[inv].all(1)]];e=e[tv]
e[:,0]-=(e[:,0].max()+e[:,0].min())/2;fz=.88*(zb-za)/np.ptp(e[:,2]);fz=min(fz,1.35*L/np.ptp(e[:,0]));e[:,2]=(e[:,2]-(e[:,2].max()+e[:,2].min())/2)*fz+(za+zb)/2;e[:,0]*=fz
e[:,1]=-.935*L-(e[:,1].max()-e[:,1])/np.ptp(e[:,1])*.10*L
st=bpy.data.meshes.new('Stemma');st.from_pydata(e.tolist(),[],inv.tolist());stemma=bpy.data.objects.new('Stemma',st);bpy.context.collection.objects.link(stemma);st.polygons.foreach_set('use_smooth',[True]*len(st.polygons));st.update();dip(st,4,30)
bpy.ops.object.select_all(action='DESELECT')
# spigoli consumati: volume fine, smussato e un po' irregolare
bpy.context.view_layer.objects.active=b;b.select_set(True)
for t,kw in(('REMESH',dict(mode='VOXEL',voxel_size=H/560)),('SMOOTH',dict(iterations=2,factor=.5))):
    m=b.modifiers.new(t,t);[setattr(m,k,w) for k,w in kw.items()]
    bpy.ops.object.modifier_apply(modifier=m.name)
from mathutils import noise
n=len(mb.vertices);q=np.empty(n*3,'f4');mb.vertices.foreach_get('co',q);q=q.reshape(-1,3);N=np.empty(n*3,'f4');mb.vertex_normals.foreach_get('vector',N);N=N.reshape(-1,3);cv=cavita(mb,10)
d=np.array([noise.fractal(Vector(x)*(9/H),1,2,4) for x in q],'f4');q+=N*(d*.0009*H-np.clip(cv-.15,0,1)*np.clip(d+.12,0,1)*.007*H)[:,None]
q[:,2]=np.clip(q[:,2],0,None);mb.vertices.foreach_set('co',q.ravel());mb.update();mb.polygons.foreach_set('use_smooth',[True]*len(mb.polygons));dip(mb,5,40)
# pietra
def pietra(nome,img):
    a=bpy.data.materials.new(nome);a.use_nodes=True;T=a.node_tree;S=next(x for x in T.nodes if x.type=='BSDF_PRINCIPLED');J=T.links.new
    def nodo(t,**k):
        x=T.nodes.new(t);[setattr(x,i,w) for i,w in k.items()];return x
    def mat(op,x,y,c=True):
        m=nodo('ShaderNodeMath',operation=op,use_clamp=c)
        for i,w in enumerate((x,y)):
            if isinstance(w,(int,float)):m.inputs[i].default_value=w
            else:J(w,m.inputs[i])
        return m.outputs[0]
    def mix(fa,x,y,modo='MIX'):
        m=nodo('ShaderNodeMix',data_type='RGBA',blend_type=modo)
        for i,w in((0,fa),(6,x),(7,y)):
            if isinstance(w,(int,float,tuple)):m.inputs[i].default_value=w
            else:J(w,m.inputs[i])
        return m.outputs[2]
    def campo(x,a1,b1):
        m=nodo('ShaderNodeMapRange',clamp=True);J(x,m.inputs[0]);m.inputs[1].default_value=a1;m.inputs[2].default_value=b1;return m.outputs[0]
    X=nodo('ShaderNodeTexCoord').outputs['Object']
    def rum(sc,det,est=None):
        m=nodo('ShaderNodeTexNoise');m.inputs['Scale'].default_value=sc/H;m.inputs['Detail'].default_value=det;w=X
        if est:
            g=nodo('ShaderNodeMapping');g.inputs['Scale'].default_value=est;J(X,g.inputs[0]);w=g.outputs[0]
        J(w,m.inputs['Vector']);return m.outputs['Fac']
    at=nodo('ShaderNodeVertexColor',layer_name='cavita');se=nodo('ShaderNodeSeparateColor');J(at.outputs[0],se.inputs[0]);fine,larga=se.outputs[0],se.outputs[1]
    gr=rum(14,8);gn=rum(420,6);col=mix(campo(gr,.35,.68),(.165,.160,.148,1),(.285,.277,.256,1));col=mix(campo(gn,.3,.7),col,mix(.35,col,(.12,.115,.105,1)))
    sg=mat('MULTIPLY',campo(rum(30,5,(1,1,.07)),.5,.72),.55);col=mix(sg,col,(.085,.082,.073,1))            # colature
    inc=mat('MAXIMUM',campo(fine,.44,.16),campo(larga,.42,.10));col=mix(mat('MULTIPLY',inc,.82),col,(.035,.033,.028,1))  # sporco negli incavi
    col=mix(mat('MULTIPLY',mat('MULTIPLY',campo(larga,.52,.25),campo(rum(9,6),.50,.66)),.55),col,(.075,.088,.045,1))     # poco muschio
    sp=mat('MULTIPLY',campo(fine,.60,.92),campo(rum(60,6),.30,.62));col=mix(mat('MULTIPLY',sp,.75),col,(.50,.485,.445,1))  # spigoli consumati
    J(col,S.inputs['Base Color']);S.inputs['Roughness'].default_value=.93;S.inputs['Metallic'].default_value=0;S.inputs['Specular IOR Level'].default_value=.25
    h=mat('ADD',mat('MULTIPLY',gn,.35,False),mat('MULTIPLY',campo(rum(95,5),.62,.45),.65,False),False)
    if img:
        t=nodo('ShaderNodeTexImage',image=img);bw=nodo('ShaderNodeRGBToBW');J(t.outputs[0],bw.inputs[0]);h=mat('ADD',h,mat('MULTIPLY',campo(bw.outputs[0],.02,.35),1.1,False),False)   # il disegno dell'armatura diventa rilievo scolpito
    bu=nodo('ShaderNodeBump');bu.inputs['Strength'].default_value=.55;bu.inputs['Distance'].default_value=.0045*H;J(h,bu.inputs['Height']);J(bu.outputs[0],S.inputs['Normal']);return a
im=max(bpy.data.images,key=lambda i:i.size[0]);me.materials.clear();me.materials.append(pietra('Pietra drago',im));me.polygons.foreach_set('material_index',[0]*len(me.polygons));mb.materials.clear();mb.materials.append(pietra('Pietra basamento',None))
st.materials.append(mb.materials[0]);im.pack();vera=[]
if K.get('flver'):
    sys.path.insert(0,os.path.expanduser('~/.claude/skills/modello-3d'));import flver
    vera=flver.carica(K['flver'],{'*':('AET574_027_a',None,None)})
    lo=np.array([v.co for x in vera for v in x.data.vertices]);d=Vector((2.9*L+1.25-lo[:,0].mean(),-lo[:,1].mean(),-lo[:,2].min()))
    for x in vera:x.location=d;x.name='Statua del gioco '+x.name
print('misure',o.dimensions[:],b.dimensions[:],'triangoli',len(me.polygons),len(mb.polygons))
sc=bpy.context.scene;w=bpy.data.worlds.new('m');sc.world=w;w.use_nodes=True;w.node_tree.nodes['Background'].inputs[0].default_value=(.33,.36,.42,1);w.node_tree.nodes['Background'].inputs[1].default_value=.55
for nome,pos,en,g,cl in(('Sole',(-6,-8,11),900,3,(1,.93,.82)),('Dietro',(6,7,9),600,4,(.7,.8,1))):
    l=bpy.data.lights.new(nome,'AREA');l.energy=en;l.size=g;l.color=cl;x=bpy.data.objects.new(nome,l);x.location=pos;x.rotation_euler=(Vector((0,0,H*.55))-Vector(pos)).to_track_quat('-Z','Y').to_euler();sc.collection.objects.link(x)
ca=bpy.data.objects.new('Camera',bpy.data.cameras.new('c'));sc.collection.objects.link(ca);sc.camera=ca;ca.data.lens=60
bpy.ops.wm.save_as_mainfile(filepath=U+'/Statua drago.blend')
sc.render.engine='CYCLES';sc.cycles.device='CPU';sc.cycles.samples=20;sc.cycles.use_denoising=True;sc.render.resolution_x=720;sc.render.resolution_y=900;sc.render.threads_mode='FIXED';sc.render.threads=10
def foto(n,pos,mira,lens=60):
    ca.location=pos;ca.data.lens=lens;ca.rotation_euler=(Vector(mira)-Vector(pos)).to_track_quat('-Z','Y').to_euler();sc.render.filepath=f'{U}/{n}.png';bpy.ops.render.render(write_still=True)
foto('fronte',(1.7 if vera else 0,-16,H*.62),(1.7 if vera else 0,0,H*.49));foto('retro',(3.5,13,H*.7),(0,0,H*.47));foto('vicino',(-1.6,-5.2,H*.42),(0,0,H*.24))
