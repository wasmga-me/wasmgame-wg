this._alpha = 100;
i = 0;
while(i <= sparkcount)
{
   var vx = sparks[i].vz * Math.cos(sparks[i].angle);
   var vy = sparks[i].vz * Math.sin(sparks[i].angle);
   sparks[i]._x += vx;
   sparks[i]._y += vy;
   sparks[i].vz -= airFric;
   if(sparks[i].vz <= 3)
   {
      sparks[i]._alpha -= 20;
   }
   if(sparks[i]._alpha <= 0)
   {
      sparks[i].visible = false;
      sparkcount--;
   }
   if(sparkcount == 0)
   {
      this.removeMovieClip();
   }
   i++;
}
