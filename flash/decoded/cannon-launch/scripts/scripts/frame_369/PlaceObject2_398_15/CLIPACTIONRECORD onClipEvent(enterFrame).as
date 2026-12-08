onClipEvent(enterFrame){
   if(_X > -400)
   {
      _X = _X - _root.speed;
   }
   else
   {
      _visible = false;
   }
}
