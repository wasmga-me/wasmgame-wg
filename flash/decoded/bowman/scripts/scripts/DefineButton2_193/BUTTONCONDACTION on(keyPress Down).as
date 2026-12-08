on(keyPress "<Down>"){
   _root._xscale *= 0.9;
   _root._yscale *= 0.9;
   _root.sign._xscale /= 0.9;
   _root.sign._yscale /= 0.9;
   _root._x += (_root.oldx - _root.oldx * 0.9) / 2;
   _root.oldx *= 0.9;
   _root._y += (_root.oldy - _root.oldy * 0.9) / 2;
   _root.oldy *= 0.9;
}
