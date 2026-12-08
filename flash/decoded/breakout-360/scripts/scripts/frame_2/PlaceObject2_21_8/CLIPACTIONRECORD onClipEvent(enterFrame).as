onClipEvent(enterFrame){
   pX = _root._xmouse;
   pY = _root._ymouse;
   radius = _root.constrainer._width / 2;
   modX = pX - _root.constrainer._x;
   modY = pY - _root.constrainer._y;
   opposite = modX;
   adjacent = modY;
   hypotenuse = Math.sqrt(opposite * opposite + adjacent * adjacent);
   percent = radius / hypotenuse;
   pX = modX * percent + _root.constrainer._x;
   pY = modY * percent + _root.constrainer._y;
   this._x = pX;
   this._y = pY;
}
