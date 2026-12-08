onClipEvent(enterFrame){
   if(_parent._x > Math.abs(_X) + 650 or _parent._x < Math.abs(_X) - 650)
   {
      _visible = false;
   }
   else
   {
      _visible = true;
   }
}
