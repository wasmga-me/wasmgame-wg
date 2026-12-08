stop();
_global.level = 1;
if(goodplay != "menu")
{
   stopAllSounds();
   backs.stop();
   backs.setVolume(100);
   goodplay = "menu";
   backs.attachSound("menu");
   backs.start(0,99999999999999);
}
