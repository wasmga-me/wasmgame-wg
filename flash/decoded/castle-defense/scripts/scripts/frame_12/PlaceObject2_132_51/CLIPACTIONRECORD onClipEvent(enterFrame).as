onClipEvent(enterFrame){
   var i = 0;
   while(i < 5)
   {
      with(eval("_parent.stickT" + i))
      {
         if(_y > _parent.sticksTx[i])
         {
            stop();
            gotoAndPlay(32);
            _y = _parent.sticksTx[i];
            eval("_parent.SFXsplatter" + random(3)).gotoAndPlay(2);
            _parent.sticksT[i] = 0;
         }
         else if(_y < _parent.sticksTx[i])
         {
            _parent.sticksT[i] += 0.5;
            _y += _parent.sticksT[i];
         }
         else if(_y == _parent.sticksTx[i])
         {
            _parent.sticksT[i]--;
            if(_parent.sticksT[i] < -30)
            {
               _parent.sticksTx[i] = random(50) + 325;
               _parent.sticksT[i] = 0;
               gotoAndStop(1);
               _x = random(550);
               _y = random(1000) - 1025;
            }
         }
      }
      i++;
   }
}
