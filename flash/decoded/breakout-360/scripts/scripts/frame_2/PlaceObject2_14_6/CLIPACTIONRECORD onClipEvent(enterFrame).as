onClipEvent(enterFrame){
   x = this._xmouse;
   y = this._ymouse * -1;
   angle = Math.atan(y / x) / 0.017453292519943295;
   if(x < 0)
   {
      angle += 180;
   }
   if(x >= 0 && y < 0)
   {
      angle += 360;
   }
   _root.wall._rotation = (angle + 90) * -1;
}
