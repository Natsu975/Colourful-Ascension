"""Esporta gli oggetti di un file Blender come punti e triangoli, per pieno.py: blender -b FILE.blend --python esce.py -- CARTELLA"""
import bpy,sys,numpy as np
U=sys.argv[sys.argv.index('--')+1]
for o in bpy.data.objects:
    if o.type!='MESH':continue
    me=o.data;me.calc_loop_triangles();p=np.empty(len(me.vertices)*3,'f4');me.vertices.foreach_get('co',p);t=np.empty(len(me.loop_triangles)*3,'i4');me.loop_triangles.foreach_get('vertices',t);p=p.reshape(-1,3);t=t.reshape(-1,3);W=np.array(o.matrix_world);p=p@W[:3,:3].T+W[:3,3]
    _,s=np.unique(np.round(p/1e-5).astype('i8'),axis=0,return_inverse=True);q=s.ravel()[t];e=np.sort(np.concatenate([q[:,[0,1]],q[:,[1,2]],q[:,[2,0]]]),1);_,c=np.unique(e,axis=0,return_counts=True)
    print('OGG',o.name,len(p),len(t),p.min(0).round(2),p.max(0).round(2),'spigoli aperti',int((c==1).sum()),'tripli',int((c>2).sum()),[m.name for m in me.materials])
    np.savez(f'{U}/{o.name}.npz',p=p.astype('f4'),t=t)
