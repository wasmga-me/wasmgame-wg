onClipEvent(enterFrame){
   if(this.count++ > 40 && _alpha)
   {
      _alpha = _alpha - 3;
      if(_alpha < 0 || count > 72)
      {
         _alpha = 0;
         alert = "";
      }
   }
}
