onClipEvent(enterFrame){
   if(_parent.v.pause)
   {
      if(pauseWasPressed == false)
      {
         intervalLeft = intervFallObj - getTimer();
      }
      pauseWasPressed = true;
      return undefined;
   }
   if(pauseWasPressed)
   {
      intervFallObj = getTimer() + intervalLeft;
      pauseWasPressed = false;
   }
   if(intervFallObj < getTimer())
   {
      intervFallObj += _parent.v.intervalFall;
      do
      {
         var Xrandom = !random(2) ? _parent.v.lastXofFallObj - random(_parent.v.distBetweenFallObj) : _parent.v.lastXofFallObj + random(_parent.v.distBetweenFallObj);
      }
      while(Xrandom > _parent.v.xMaxFallObject or Xrandom < _parent.v.xMinFallObject);
      _parent.v.fallNumber++;
      duplicateMovieClip(_parent.fallingObject,"mc" + _parent.v.fallNumber,16384 + _parent.v.fallNumber);
      _parent["mc" + _parent.v.fallNumber]._x = Xrandom;
      _parent["mc" + _parent.v.fallNumber].gotoAndPlay("fall");
      _parent.v.lastXofFallObj = Xrandom;
   }
   _parent.v.moving = false;
   if(Key.isDown(37) and !Key.isDown(39))
   {
      if(_parent.barre._x > _parent.v.xMinFallObject)
      {
         _parent.v.move = - _parent.v.PlateSpeed;
         _parent.barre._x -= _parent.v.PlateSpeed;
         _parent.v.moving = true;
      }
   }
   else if(Key.isDown(39) and !Key.isDown(37))
   {
      if(_parent.barre._x < _parent.v.xMaxFallObject)
      {
         _parent.v.move = _parent.v.PlateSpeed;
         _parent.barre._x += _parent.v.PlateSpeed;
         _parent.v.moving = true;
      }
   }
   if(_parent.food28._currentframe != 1 and _parent.food28._currentframe != _parent.v.breadSlice)
   {
      _parent.v.gameOver = true;
      _parent.gotoAndPlay("gameover");
   }
}
