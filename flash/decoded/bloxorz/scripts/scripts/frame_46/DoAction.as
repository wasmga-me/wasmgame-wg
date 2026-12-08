stop();
if(goodplay != "game")
{
   backs.stop();
   backs.setVolume(18);
   goodplay = "game";
   backs.attachSound("ambient");
   backs.start(0,99999999999999);
}
movesrem = moves;
pauseness = false;
