onClipEvent(mouseDown){
   if(_parent._xmouse >= 24 && 584 >= _parent._xmouse && _parent._ymouse >= 24 && 504 >= _parent._ymouse)
   {
      if(_parent.vCC == _parent.cmNothing && !_parent.vDialog)
      {
         _parent.vCC = _parent.cmBMCalc;
      }
   }
   else
   {
      fscommand("104",0);
   }
}
