_global.xGap = 32;
_global.yGap = 16;
_global.xShift = 10;
_global.yShift = 5;
_global.xStart = 0;
_global.yStart = 130;
_global.gravity = 2;
_global.selectedness = "block";
winning = false;
exiting = false;
landable = [];
i = 0;
a = 0;
blockfalltime = 0;
blocktypes = {b:"normalblock",s:"softswitch",h:"hardswitch",l:"doorblockl",k:"doorblockl",r:"doorblockr",q:"doorblockr",e:"endblock",v:"splitswitch",f:"fallblock"};
yp = 0;
while(yp < 10)
{
   xp = 14;
   while(xp > -1)
   {
      i++;
      if(levels[level][yp].charAt(xp) != " ")
      {
         type = levels[level][yp].charAt(xp);
         duplicateMovieClip(stone0,"stone" + xp + "," + yp,16384 + i);
         set("stone" + xp + "," + yp + "._x",xStart + xp * xGap + yp * xShift);
         set("stone" + xp + "," + yp + "._y",yStart - xp * yShift + yp * yGap);
         this["stone" + xp + "," + yp].gotoAndStop(blocktypes[type]);
         if(type == "l" || type == "r")
         {
            set("stone" + xp + "," + yp + ".starton",false);
         }
         else if(type == "k" || type == "q")
         {
            set("stone" + xp + "," + yp + ".starton",true);
         }
         a++;
         landable.push([xp,yp]);
         this["stone" + xp + "," + yp].blockfall = random(6);
         if(type != "e")
         {
            duplicateMovieClip(landmask.maskstone0,"maskstone" + xp + "," + yp,16384 + i);
            set("landmask.maskstone" + xp + "," + yp + "._x",xStart + xp * xGap + yp * xShift);
            set("landmask.maskstone" + xp + "," + yp + "._y",yStart - xp * yShift + yp * yGap);
         }
      }
      xp--;
   }
   yp++;
}
countdown = 16;
sky.digit1.gotoAndStop(Number(levelcodes[_global.level].charAt(0)) + 1);
sky.digit2.gotoAndStop(Number(levelcodes[_global.level].charAt(1)) + 1);
sky.digit3.gotoAndStop(Number(levelcodes[_global.level].charAt(2)) + 1);
sky.digit4.gotoAndStop(Number(levelcodes[_global.level].charAt(3)) + 1);
sky.digit5.gotoAndStop(Number(levelcodes[_global.level].charAt(4)) + 1);
sky.digit6.gotoAndStop(Number(levelcodes[_global.level].charAt(5)) + 1);
