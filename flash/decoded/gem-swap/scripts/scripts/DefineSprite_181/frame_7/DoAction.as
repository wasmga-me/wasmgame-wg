function doSwap(trips)
{
   if(trips)
   {
      offset = 36;
      picks = [this.d41,this.d42];
      swing = [2,3,5,8,8,5,3,2];
      swaps = [];
      swaps.push(picks[0].x - picks[1].x);
      swaps.push(picks[0].y - picks[1].y);
      swaps.push(0);
      swaps.push(trips);
   }
   d11.swap = false;
   var _loc1_;
   if(swaps[2] < offset)
   {
      _loc1_ = swing.pop();
      swaps[2] += _loc1_;
      picks[0]._x -= swaps[0] * _loc1_;
      picks[1]._x += swaps[0] * _loc1_;
      picks[0]._y -= swaps[1] * _loc1_;
      picks[1]._y += swaps[1] * _loc1_;
      d11.swap = true;
   }
   else if(swaps[3] != 1)
   {
      if(swaps[3] == 2)
      {
         swing = [2,3,5,8,8,5,3,2,0,0,0,0,0,0,0,0];
         swaps[0] *= -1;
         swaps[1] *= -1;
         swaps[2] = 0;
         swaps[3] = 3;
         picks[0].swapDepths(picks[1]);
         mark1._visible = false;
         mark2._visible = false;
         d32.play();
         d41.play();
         d52.play();
         d11.swap = true;
      }
      else if(swaps[3] > 2)
      {
         mark1._visible = true;
         mark2._visible = true;
         d11.wait = 60;
      }
   }
}
stop();
_parent.grid._visible = false;
