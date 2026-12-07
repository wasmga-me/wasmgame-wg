sky.play();
exp = block.xp + 0.5;
eyp = block.yp - 0.5;
rxp = xStart + exp * xGap + eyp * xShift;
ryp = yStart - exp * yShift + eyp * yGap;
yp = 0;
while(yp < 10)
{
   xp = 14;
   while(xp > -1)
   {
      if(winning)
      {
         if(blockfalltime > this["stone" + xp + "," + yp].blockfall)
         {
            theta = Math.atan2(this["stone" + xp + "," + yp]._y - ryp,rxp - this["stone" + xp + "," + yp]._x);
            this["stone" + xp + "," + yp]._alpha -= 5;
            this["stone" + xp + "," + yp]._x -= (100 - this["stone" + xp + "," + yp]._alpha) * Math.sin(theta) * 0.5;
            this["stone" + xp + "," + yp]._y -= (100 - this["stone" + xp + "," + yp]._alpha) * Math.cos(theta) * 0.5;
         }
      }
      else if(blockfalltime > this["stone" + xp + "," + yp].blockfall)
      {
         this["stone" + xp + "," + yp]._alpha -= 10;
         this["stone" + xp + "," + yp]._y += (100 - this["stone" + xp + "," + yp]._alpha) * 0.5;
      }
      xp--;
   }
   yp++;
}
blockfalltime++;
