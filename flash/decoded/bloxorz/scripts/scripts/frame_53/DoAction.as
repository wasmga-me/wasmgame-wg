removeMovieClip(block);
removeMovieClip(block2);
removeMovieClip(block3);
removeMovieClip(shadowsandglow);
removeMovieClip(sky);
removeMovieClip(clonk);
removeMovieClip(clonk2);
removeMovieClip(menuness);
removeMovieClip(landmask);
yp = 0;
while(yp < 10)
{
   xp = 14;
   while(xp > -1)
   {
      removeMovieClip(this["stone" + xp + "," + yp]);
      xp--;
   }
   yp++;
}
if(winning)
{
   _global.level++;
   if(_global.level == 34)
   {
      gotoAndStop(20);
      skiptoend = true;
   }
   else
   {
      gotoAndPlay(46);
   }
}
else if(exiting)
{
   gotoAndStop(20);
   skiptomenu = true;
}
else
{
   falls++;
   moves = movesrem;
   gotoAndPlay(47);
}
