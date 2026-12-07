onClipEvent(enterFrame){
   pauseTime--;
   qualityTime--;
   if(Key.isDown(80) && !_root.cubeField.Dead && !_root.cubeField.Idle)
   {
      if(pauseTime < 0)
      {
         _root.cubeField.Paused = !_root.cubeField.Paused;
         _root.pauseMessage._visible = _root.cubeField.Paused;
         pauseTime = 16;
      }
   }
   else
   {
      pauseTime = 0;
   }
   if(Key.isDown(81))
   {
      if(qualityTime < 0)
      {
         if(_root._quality == "HIGH")
         {
            _root._quality = "MEDIUM";
         }
         else if(_root._quality == "MEDIUM")
         {
            _root._quality = "LOW";
         }
         else
         {
            _root._quality = "HIGH";
         }
         _root.qualityIndicator.Show();
         qualityTime = 16;
      }
   }
   else
   {
      qualityTime = 0;
   }
   _root.cubeField.Update();
}
