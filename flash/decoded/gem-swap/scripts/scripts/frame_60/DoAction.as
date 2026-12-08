if(!playing)
{
   if(endgame._visible)
   {
      endgame.view(true);
   }
   else
   {
      okay = true;
      doPause();
   }
}
play();
