trace(levelNo);
if(levelNo == 16)
{
   stopAllSounds();
   gotoAndStop("ENDGAME");
}
else
{
   gotoAndStop("GAME");
}
