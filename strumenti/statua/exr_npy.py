"""blender --background --factory-startup --python exr_npy.py -- FOTO.exr USCITA.npy : foto HDR in numeri (colori lineari, prima riga in alto)"""
import bpy,sys,numpy as np
f,o=sys.argv[sys.argv.index('--')+1:][:2];i=bpy.data.images.load(f);i.colorspace_settings.name='Non-Color';w,h=i.size
a=np.empty(w*h*i.channels,'f4');i.pixels.foreach_get(a);np.save(o,a.reshape(h,w,-1)[::-1,:,:3]);print('FATTO',w,h)
