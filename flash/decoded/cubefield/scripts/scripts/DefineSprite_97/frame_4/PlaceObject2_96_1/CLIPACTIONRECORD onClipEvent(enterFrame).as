onClipEvent(enterFrame){
   if(inst)
   {
      _X = _X + (speed + _root.cubeField.XVelocity * _xscale / 750);
      if(_X > 200 + halfWidth && Math.random() < 0.005)
      {
         _X = -200 - halfWidth;
         resetSize();
      }
   }
}
