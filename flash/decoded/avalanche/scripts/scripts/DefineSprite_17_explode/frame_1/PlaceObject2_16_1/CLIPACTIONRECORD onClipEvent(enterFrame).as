onClipEvent(enterFrame){
   _parent._x += hmov;
   _parent._y += vmov;
   _alpha = _alpha - 2;
   if(_alpha <= 0)
   {
      _parent.removeMovieClip();
   }
}
