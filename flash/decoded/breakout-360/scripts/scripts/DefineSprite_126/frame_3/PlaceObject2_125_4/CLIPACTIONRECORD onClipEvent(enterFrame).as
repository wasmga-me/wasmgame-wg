onClipEvent(enterFrame){
   if(100 >= this._alpha)
   {
      this._alpha += 5;
   }
   xsin += 1;
   _Y = Math.sin(xsin / 10) * 10 + 200;
   _yscale = _xscale = Math.cos(xsin / 20) * 5 + 100;
}
