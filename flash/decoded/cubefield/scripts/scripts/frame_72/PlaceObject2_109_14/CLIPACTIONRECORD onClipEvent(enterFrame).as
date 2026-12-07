onClipEvent(enterFrame){
   if(_visible)
   {
      _alpha = _alpha + (AlphaTarget - _alpha) / 2;
      if(_alpha < 1)
      {
         _visible = false;
      }
      timer--;
      if(timer < 0)
      {
         AlphaTarget = 0;
      }
   }
}
