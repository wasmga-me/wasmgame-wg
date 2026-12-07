onClipEvent(enterFrame){
   if(currently == "falling")
   {
      if(!deptherised)
      {
         deptherised = true;
         deptheriser();
      }
      _X = _X + xs;
      _Y = _Y + ys;
      ys += gravity;
   }
   if(_Y > 1000)
   {
      _parent.play();
      if(_parent._currentframe == 50)
      {
         _parent.block3.gotoAndPlay(105);
      }
   }
   if(selectedness == "block2")
   {
      if(Key.isDown(37) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            cancelselecta();
            _parent.moves++;
            gotoAndPlay(2);
         }
      }
      if(Key.isDown(38) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            cancelselecta();
            _parent.moves++;
            gotoAndPlay(12);
         }
      }
      if(Key.isDown(39) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            cancelselecta();
            _parent.moves++;
            gotoAndPlay(22);
         }
      }
      if(Key.isDown(40) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            cancelselecta();
            _parent.moves++;
            gotoAndPlay(32);
         }
      }
   }
}
