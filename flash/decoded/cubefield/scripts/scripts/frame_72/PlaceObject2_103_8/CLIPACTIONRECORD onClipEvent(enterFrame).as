onClipEvent(enterFrame){
   _Y = _Y + (YTarget - _Y) / 4;
   if(fade)
   {
      if(_alpha <= 0)
      {
         fade = false;
         _Y = YTarget = 320;
      }
      _alpha = _alpha - 6;
   }
   if(blinkTime > 0)
   {
      _visible = blinkTime-- % 6 < 3;
   }
   else
   {
      _visible = true;
   }
}
