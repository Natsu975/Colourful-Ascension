"""Riduce un pezzo e ne cuoce colore, rilievo e ombre (solo processore). blender -b FILE.blend --python cuoci.py -- IMPOSTAZIONI.json PEZZO CARTELLA
"cuoci": {PEZZO: {"oggetti": {nome in Blender: triangoli}, "lato": 2048, "uv": "sue" | "nuove", "distanza": 0.08, "pieno": "file.npz"}}. "pieno" (fatto da pieno.py): la forma viene da li', senza buchi; i colori dagli oggetti; "tappo": [r,g,b] = tinta di buchi e tagli (serve se il modello ha una texture, non per la pietra). Nel file il davanti guarda -Y, in piedi su Z, misure in metri."""
import bpy,sys,json,time,numpy as np
F,Q,U=sys.argv[sys.argv.index('--')+1:][:3];I=json.load(open(F,encoding='utf-8'))['cuoci'][Q];t0=time.time();D=bpy.data.objects;LATO=I.get('lato',1024);alti=[D[k] for k in I['oggetti']];bassi=[]
def maglia(n,p,t):
    m=bpy.data.meshes.new(n);m.vertices.add(len(p));m.vertices.foreach_set('co',p.ravel());m.loops.add(t.size);m.loops.foreach_set('vertex_index',t.ravel());m.polygons.add(len(t));m.polygons.foreach_set('loop_start',np.arange(0,t.size,3,dtype='i4'));m.update(calc_edges=True)
    x=bpy.data.objects.new(n,m);bpy.context.collection.objects.link(x);return x
def tinta(c):
    m=bpy.data.materials.new('tappo');m.use_nodes=True;x=next(x for x in m.node_tree.nodes if x.type=='BSDF_PRINCIPLED');x.inputs['Base Color'].default_value=(*c,1);x.inputs['Roughness'].default_value=.9;return m
quali=alti
if I.get('pieno'):
    z=np.load(f"{U}/{I['pieno']}");quali=[maglia('pieno',z['p'],z['t'])];s=maglia('sotto',z['sotto_p'],z['sotto_t']);s.data.materials.append(tinta(I['tappo']) if 'tappo' in I else alti[0].data.materials[0]);w=np.full(len(s.data.vertices)*4,.5,'f4');s.data.color_attributes.new('cavita','FLOAT_COLOR','POINT').data.foreach_set('color',w);I['oggetti']['pieno']=sum(I['oggetti'].values());alti=alti+[s]
bpy.ops.object.select_all(action='DESELECT')
for o in quali:
    n=o.copy();n.data=o.data.copy();bpy.context.collection.objects.link(n);bpy.context.view_layer.objects.active=n;m=n.modifiers.new('D','DECIMATE');m.ratio=min(1,I['oggetti'][o.name]/sum(len(p.vertices)-2 for p in n.data.polygons));m.use_collapse_triangulate=True;n.select_set(True);bpy.ops.object.modifier_apply(modifier='D');bassi.append(n)
if len(bassi)>1:bpy.ops.object.join()
B=bpy.context.view_layer.objects.active;me=B.data;me.polygons.foreach_set('use_smooth',[True]*len(me.polygons))
if I.get('uv','nuove')=='nuove':
    while me.uv_layers:me.uv_layers.remove(me.uv_layers[0])
    me.uv_layers.new(name='UV');bpy.ops.object.mode_set(mode='EDIT');bpy.ops.mesh.select_all(action='SELECT');bpy.ops.uv.smart_project(angle_limit=1.15,island_margin=.004);bpy.ops.object.mode_set(mode='OBJECT')
sc=bpy.context.scene;sc.render.engine='CYCLES';sc.cycles.device='CPU';sc.render.threads_mode='FIXED';sc.render.threads=6;sc.cycles.use_denoising=False
mt=bpy.data.materials.new('cotto');mt.use_nodes=True;im=mt.node_tree.nodes.new('ShaderNodeTexImage');mt.node_tree.nodes.active=im;me.materials.clear();me.materials.append(mt);me.polygons.foreach_set('material_index',[0]*len(me.polygons))
for x in D:x.hide_render=x not in alti+[B]
for o in alti:o.select_set(True)
B.select_set(True);bpy.context.view_layer.objects.active=B;b=sc.render.bake;b.use_selected_to_active=True;b.max_ray_distance=I.get('distanza',.08);b.cage_extrusion=b.max_ray_distance*.4;R={}
metalli=[]                                                         # il metallo in Blender non ha colore diffuso: si spegne per il colore e si cuoce a parte
for m in {s.material for o in alti for s in o.material_slots if s.material}:
    for x in m.node_tree.nodes:
        if x.type=='BSDF_PRINCIPLED' and (x.inputs['Metallic'].is_linked or x.inputs['Metallic'].default_value>0):
            i=x.inputs['Metallic'];metalli.append((m.node_tree,x,i.links[0].from_socket if i.is_linked else None,i.default_value));[m.node_tree.links.remove(l) for l in list(i.links)];i.default_value=0
for tipo,camp,lato in(('DIFFUSE',4,LATO),('NORMAL',4,LATO),('AO',16,LATO//2))+((('EMIT',4,LATO),) if metalli else ()):
    if tipo=='EMIT':
        for T,x,da,v in metalli:
            x.inputs['Emission Strength'].default_value=1;c=x.inputs['Emission Color'];[T.links.remove(l) for l in list(c.links)]
            if da:T.links.new(da,c)
            else:c.default_value=(v,v,v,1)
    b.margin=12*lato//LATO;sc.cycles.samples=camp;i=bpy.data.images.new(tipo,lato,lato,float_buffer=True,is_data=tipo!='DIFFUSE');im.image=i;bpy.ops.object.bake(type=tipo,**({'pass_filter':{'COLOR'}} if tipo=='DIFFUSE' else {}))
    a=np.empty(lato*lato*4,'f4');i.pixels.foreach_get(a);a=a.reshape(lato,lato,4)[::-1,:,:3].copy();R[tipo]=a if lato==LATO else a.repeat(2,0).repeat(2,1);print('cotto',Q,tipo,a.mean((0,1)).round(3),round(time.time()-t0),'s',flush=True)
me.calc_loop_triangles();me.calc_tangents();n=len(me.loops);g=lambda w,c,k:(lambda a:(w.foreach_get(c,a),a.reshape(-1,k))[1])(np.empty(len(w)*k,'f4'))
v=np.empty(n,'i4');me.loops.foreach_get('vertex_index',v);T=np.empty(len(me.loop_triangles)*3,'i4');me.loop_triangles.foreach_get('loops',T);W=np.array(B.matrix_world);p=g(me.vertices,'co',3)@W[:3,:3].T+W[:3,3];sw=lambda a:a[:,[0,2,1]]
np.savez(f'{U}/{Q}.npz',p=sw(p[v]),n=sw(g(me.loops,'normal',3)),t=sw(g(me.loops,'tangent',3)),s=g(me.loops,'bitangent_sign',1),uv=g(me.uv_layers[0].data,'uv',2)*[1,-1]+[0,1],i=T.reshape(-1,3),colore=R['DIFFUSE'],normale=R['NORMAL'],ombra=R['AO'],**({'metallo':R['EMIT'][:,:,0]} if metalli else {}))
print('fatto',Q,len(me.vertices),'punti',len(me.loop_triangles),'triangoli',round(time.time()-t0),'s')
