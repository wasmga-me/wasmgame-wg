onClipEvent(enterFrame){
   if(inst)
   {
      _X = _X + 0.001 * _xscale * _root.cubeField.XVelocity;
      if(_X > 300 + _width)
      {
         reset();
         _X = -300 - _width;
      }
      else if(_X < -300 - _width)
      {
         reset();
         _X = 300 + _width;
      }
   }
}
