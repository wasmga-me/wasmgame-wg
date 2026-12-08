onClipEvent(load){
   hmov = 0;
   highest = 0;
   vmov = 0;
   dir = 1;
   speed = 8;
   termv = 15;
   offset = 1;
   dtime = 50;
   dbase = 30;
   drand = 20;
   deathscroll = 0;
   drot = 0;
   dcnt = 0;
   blspeed = 5;
   jump = 19.5;
   kabcnt = 0;
   deathcnt = 0;
   dboom = 30;
   wjing = false;
   _global.dubs = 1;
   storex = new Array();
   storey = new Array();
   _root.tutsong.start(0,1000000);
   _root.tutsong.setVolume(50);
   _global.gpause = false;
}
