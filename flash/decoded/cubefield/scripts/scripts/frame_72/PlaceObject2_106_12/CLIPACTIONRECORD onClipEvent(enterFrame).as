onClipEvent(enterFrame){
   if(_root.cubeField != null)
   {
      if(!_root.cubeField.Idle && !_root.cubeField.Dead && !_root.cubeField.Paused)
      {
         _root.Score += _root.cubeField.SpeedTarget;
         distanceText.text = "" + _root.Score;
      }
   }
}
