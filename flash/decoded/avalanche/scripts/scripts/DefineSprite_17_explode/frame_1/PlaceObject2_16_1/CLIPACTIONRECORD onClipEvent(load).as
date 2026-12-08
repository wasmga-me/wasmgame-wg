onClipEvent(load){
   g = _parent._rotation * 0.01745;
   hmov = Math.cos(g) * (random(3) + 3);
   vmov = Math.sin(g) * (random(3) + 3);
}
