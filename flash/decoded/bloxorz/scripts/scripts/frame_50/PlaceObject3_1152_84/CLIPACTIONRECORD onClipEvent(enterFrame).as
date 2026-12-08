onClipEvent(enterFrame){
   if(selectedness == "block")
   {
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
   }
   pb2x = _parent.block2.xp;
   pb2y = _parent.block2.yp;
   pb3x = _parent.block3.xp;
   pb3y = _parent.block3.yp;
   if(_parent.block2._currentframe > 11 && _parent.block2._currentframe < 21)
   {
      pb2y--;
   }
   if(_parent.block3._currentframe > 11 && _parent.block3._currentframe < 21)
   {
      pb3y--;
   }
   if(_parent.block2._currentframe > 31 && _parent.block2._currentframe < 41)
   {
      pb2y++;
   }
   if(_parent.block3._currentframe > 31 && _parent.block3._currentframe < 41)
   {
      pb3y++;
   }
   if(pb2y != pb3y)
   {
      if(pb2y < pb3y == _parent.block2.getDepth() > _parent.block3.getDepth())
      {
         _parent.block2.swapDepths(_parent.block3);
      }
   }
   else if(pb2x > pb3x == _parent.block2.getDepth() > _parent.block3.getDepth())
   {
      _parent.block2.swapDepths(_parent.block3);
   }
   if(Key.isDown(37) && !_parent.pauseness)
   {
      if(_currentframe == 1)
      {
         gotoAndPlay(2);
         _parent.moves++;
      }
      if(_currentframe == 41)
      {
         gotoAndPlay(42);
         _parent.moves++;
      }
      if(_currentframe == 81)
      {
         gotoAndPlay(82);
         _parent.moves++;
      }
   }
   if(Key.isDown(38) && !_parent.pauseness)
   {
      if(_currentframe == 1)
      {
         gotoAndPlay(12);
         _parent.moves++;
      }
      if(_currentframe == 41)
      {
         gotoAndPlay(52);
         _parent.moves++;
      }
      if(_currentframe == 81)
      {
         gotoAndPlay(92);
         _parent.moves++;
      }
   }
   if(Key.isDown(39) && !_parent.pauseness)
   {
      if(_currentframe == 1)
      {
         gotoAndPlay(22);
         _parent.moves++;
      }
      if(_currentframe == 41)
      {
         gotoAndPlay(62);
         _parent.moves++;
      }
      if(_currentframe == 81)
      {
         gotoAndPlay(102);
         _parent.moves++;
      }
   }
   if(Key.isDown(40) && !_parent.pauseness)
   {
      if(_currentframe == 1)
      {
         gotoAndPlay(32);
         _parent.moves++;
      }
      if(_currentframe == 41)
      {
         gotoAndPlay(72);
         _parent.moves++;
      }
      if(_currentframe == 81)
      {
         gotoAndPlay(112);
         _parent.moves++;
      }
   }
   if(_Y > 1000)
   {
      _parent.play();
   }
}
