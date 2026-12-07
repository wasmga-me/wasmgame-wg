onClipEvent(enterFrame){
   _root.power = 10 + meter._xscale / 2;
   if(Key.isDown(32) && _parent._parent.active && _root.active)
   {
      stop();
   }
}
