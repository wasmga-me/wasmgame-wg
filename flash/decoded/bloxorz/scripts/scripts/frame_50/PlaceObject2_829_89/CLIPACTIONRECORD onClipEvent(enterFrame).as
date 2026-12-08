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
         _parent.block2.gotoAndPlay(105);
      }
   }
   if(selectedness == "block3")
   {
      if(Key.isDown(37) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            gotoAndPlay(2);
            _parent.moves++;
            cancelselecta();
         }
      }
      if(Key.isDown(38) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            _parent.moves++;
            gotoAndPlay(12);
            cancelselecta();
         }
      }
      if(Key.isDown(39) && !_parent.pauseness)
      {
         if(_currentframe == 1)
         {
            _parent.moves++;
            gotoAndPlay(22);
            cancelselecta();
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
