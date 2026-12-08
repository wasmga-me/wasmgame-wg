onClipEvent(load){
   _visible = false;
   gotoAndStop("land");
   play();
   this.swapDepths(_parent.i + 11);
   dir = "none";
   launchspeed = {up:[-3,3],down:[3,8],left:[-6,5],right:[6,0]};
   currently = "alive";
   xp = _parent.levels[level][10][0];
   yp = _parent.levels[level][10][1];
   reposition = function()
   {
      _X = xStart + xp * xGap + yp * xShift;
      _Y = yStart - xp * yShift + yp * yGap;
   };
   cancelselecta = function()
   {
      if(selecta._currentframe < 30)
      {
         selecta.gotoAndPlay(30);
      }
   };
   rejoinblocks = function(type, slip)
   {
      _global.selectedness = "block";
      _visible = false;
      _parent.block3._visible = false;
      _parent.shadowsandglow.blockshadow2._visible = false;
      _parent.shadowsandglow.blockshadow3._visible = false;
      _parent.block.xp = xp;
      _parent.block.yp = yp;
      if(type == "long")
      {
         if(!slip)
         {
            _parent.block.xp--;
         }
         _parent.block.gotoAndPlay("longjoin");
      }
      if(type == "far")
      {
         if(!slip)
         {
            _parent.block.yp++;
         }
         _parent.block.gotoAndPlay("farjoin");
      }
   };
   overair2 = function(type, buttoncheck)
   {
      upsquare = _parent.levels[level][yp].charCodeAt(xp) > 47;
      doors = "lkrq";
      fremes = [40,40,130,130];
      i = 0;
      while(i < 4)
      {
         if(_parent.levels[level][yp].charAt(xp) == doors.charAt(i) && _parent["stone" + xp + "," + yp]._currentframe != fremes[i])
         {
            upsquare = false;
         }
         i++;
      }
      above = _parent.levels[level][yp].charAt(xp);
      changebackdir = false;
      if(dir == "none")
      {
         changebackdir = true;
         if(above == "l" || above == "k")
         {
            dir = "right";
         }
         else if(above == "r" || above == "q")
         {
            dir = "left";
         }
      }
      if(!upsquare)
      {
         uptype = "none";
      }
      else
      {
         switch(above)
         {
            case "b":
            case "s":
            case "v":
            case "e":
            case "h":
               uptype = "stone";
               break;
            case "f":
               uptype = "hollow";
               break;
            case "l":
            case "r":
            case "k":
            case "q":
               uptype = "metal";
         }
      }
      if(upsquare)
      {
         gotoAndStop(type);
      }
      else
      {
         deptherised = false;
         currently = "falling";
         xs = launchspeed[dir][0];
         ys = launchspeed[dir][1];
         gotoAndPlay("fall" + dir);
      }
      if(_parent.levels[level][yp].charAt(xp) == "s" && buttoncheck)
      {
         _parent.clonk.gotoAndPlay("smallswitch");
         g = 0;
         while(g < _parent.levels[level][11]["swatch" + xp + "" + yp].length)
         {
            tempathing = _parent.levels[level][11]["swatch" + xp + "" + yp][g];
            currentdoor = _parent["stone" + tempathing[0] + "," + tempathing[1]]._currentframe;
            if(tempathing[2] == "off" || tempathing[2] == "onoff" && (currentdoor == 40 || currentdoor == 130))
            {
               _parent["stone" + tempathing[0] + "," + tempathing[1]].flasher.gotoAndPlay(2);
            }
            if(tempathing[2] == "on" || tempathing[2] == "onoff" && (currentdoor == 33 || currentdoor == 123))
            {
               _parent["stone" + tempathing[0] + "," + tempathing[1]].flasher.gotoAndPlay(22);
            }
            if((currentdoor == 33 || currentdoor == 123) && tempathing[2] != "off")
            {
               _parent["stone" + tempathing[0] + "," + tempathing[1]].play();
            }
            else if((currentdoor == 40 || currentdoor == 130) && tempathing[2] != "on")
            {
               _parent["stone" + tempathing[0] + "," + tempathing[1]].play();
            }
            g++;
         }
      }
      if(changebackdir)
      {
         dir = "none";
      }
      if(yp == _parent.block3.yp && xp + 1 == _parent.block3.xp)
      {
         rejoinblocks("long",true);
      }
      if(yp == _parent.block3.yp && xp - 1 == _parent.block3.xp)
      {
         rejoinblocks("long",false);
      }
      if(yp - 1 == _parent.block3.yp && xp == _parent.block3.xp)
      {
         rejoinblocks("far",true);
      }
      if(yp + 1 == _parent.block3.yp && xp == _parent.block3.xp)
      {
         rejoinblocks("far",false);
      }
      if(uptype == "stone")
      {
         _parent.clonk2.gotoAndPlay("clonk");
      }
      else if(uptype == "metal")
      {
         _parent.clonk2.gotoAndPlay("metal");
      }
      else if(uptype == "hollow")
      {
         _parent.clonk2.gotoAndPlay("hollow");
      }
   };
   deptheriser = function()
   {
      ypp = 0;
      while(ypp < 10)
      {
         xpp = 14;
         while(xpp > -1)
         {
            xp2 = xp;
            yp2 = yp;
            if(dir == "up")
            {
               yp2--;
            }
            else if(dir == "down")
            {
               yp2 += 2;
            }
            if(ypp > yp2 || xpp < xp2)
            {
               _parent["stone" + xpp + "," + ypp].swapDepths(_parent["stone" + xpp + "," + ypp].getDepth() + 200);
               if(_parent.block3.xp == xpp && _parent.block3.yp == ypp)
               {
                  _parent.block3.swapDepths(_parent.block3.getDepth() + 200);
                  _parent.landmask.swapDepths(_parent.landmask.getDepth() + 200);
                  _parent.shadowsandglow.swapDepths(_parent.shadowsandglow.getDepth() + 200);
               }
            }
            xpp--;
         }
         ypp++;
      }
   };
   reposition();
}
