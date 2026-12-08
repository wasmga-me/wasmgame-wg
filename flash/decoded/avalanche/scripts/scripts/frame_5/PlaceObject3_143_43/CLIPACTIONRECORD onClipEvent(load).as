onClipEvent(load){
   hmov = 0;
   highest = 0;
   vmov = 0;
   vmovb = 0;
   dir = 1;
   speed = 8;
   wjing = false;
   wallspeed = 0;
   termv = 15;
   offset = 1;
   dtime = 50;
   dbase = 30;
   drand = 20;
   _global.difficulty = 0;
   if(_global.difficulty == 1)
   {
      dbase = 21;
   }
   if(_global.difficulty == 2)
   {
      dbase = 12;
   }
   if(_global.difficulty == 3)
   {
      dbase = 7;
      drand = 15;
   }
   deathscroll = 0;
   drot = 0;
   dcnt = 0;
   blspeed = 5;
   jump = 19.5;
   kabcnt = 0;
   deathcnt = 0;
   dboom = 30;
   _global.dubs = 1;
   _root.gameSong.start(0,1000000);
   _root.gameSong.setVolume(50);
   _global.gpause = false;
}
