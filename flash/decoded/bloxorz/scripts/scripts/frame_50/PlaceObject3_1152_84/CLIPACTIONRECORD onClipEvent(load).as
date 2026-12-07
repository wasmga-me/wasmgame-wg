onClipEvent(load){
   gotoAndStop("land");
   play();
   this.swapDepths(_parent.i + 10);
   dir = "none";
   launchspeedroll = {up:[-3,3],down:[3,8],left:[-6,5],right:[6,0]};
   launchspeedhalf = {up:[-3,3],down:[3,8],left:[-6,5],right:[6,0]};
   launchspeedfull = {up:[-3,3],down:[3,8],left:[0,5],right:[1,0]};
   launchspeedtall = {up:[-3,3],down:[3,8],left:[-3,5],right:[3,0]};
   currently = "alive";
   _parent.detractor = true;
   xp = _parent.levels[level][10][0];
   yp = _parent.levels[level][10][1];
   reposition = function()
   {
      _X = xStart + xp * xGap + yp * xShift;
      _Y = yStart - xp * yShift + yp * yGap;
   };
   overair2 = function(type, buttoncheck)
   {
      upsquare = _parent.levels[level][yp].charCodeAt(xp) > 47;
      longsquare = _parent.levels[level][yp].charCodeAt(xp + 1) > 47;
      farsquare = _parent.levels[level][yp - 1].charCodeAt(xp) > 47;
      uptypetemp = _parent.levels[level][yp].charAt(xp);
      longtypetemp = _parent.levels[level][yp].charAt(xp + 1);
      fartypetemp = _parent.levels[level][yp - 1].charAt(xp);
      doors = "lkrq";
      fremes = [40,40,130,130];
      i = 0;
      while(i < 4)
      {
         if(_parent.levels[level][yp].charAt(xp) == doors.charAt(i) && _parent["stone" + xp + "," + yp]._currentframe != fremes[i])
         {
            upsquare = false;
         }
         if(_parent.levels[level][yp].charAt(xp + 1) == doors.charAt(i) && _parent["stone" + Number(xp + 1) + "," + yp]._currentframe != fremes[i])
         {
            longsquare = false;
         }
         if(_parent.levels[level][yp - 1].charAt(xp) == doors.charAt(i) && _parent["stone" + xp + "," + Number(yp - 1)]._currentframe != fremes[i])
         {
            farsquare = false;
         }
         i++;
      }
      if(!upsquare)
      {
         uptype = "none";
      }
      else
      {
         switch(uptypetemp)
         {
            case "b":
            case "s":
            case "v":
            case "h":
               uptype = "stone";
               break;
            case "f":
               uptype = "hollow";
               break;
            case "e":
               uptype = "none";
               break;
            case "l":
            case "r":
            case "k":
            case "q":
               uptype = "metal";
         }
      }
      if(!farsquare)
      {
         fartype = "none";
      }
      else
      {
         switch(fartypetemp)
         {
            case "b":
            case "s":
            case "v":
            case "h":
               fartype = "stone";
               break;
            case "f":
               fartype = "hollow";
               break;
            case "e":
               fartype = "none";
               break;
            case "l":
            case "r":
            case "k":
            case "q":
               fartype = "metal";
         }
      }
      if(!longsquare)
      {
         longtype = "none";
      }
      else
      {
         switch(longtypetemp)
         {
            case "b":
            case "s":
            case "v":
            case "h":
               longtype = "stone";
               break;
            case "f":
               longtype = "hollow";
               break;
            case "e":
               longtype = "none";
               break;
            case "l":
            case "r":
            case "k":
            case "q":
               longtype = "metal";
         }
      }
      if(type == "long")
      {
         if(dir == "left" || dir == "right")
         {
            if(upsquare && longsquare)
            {
               _parent.clonk.gotoAndPlay("clonk");
               gotoAndStop(type);
            }
            else if(!upsquare && !longsquare)
            {
               deptherised = false;
               currently = "falling";
               xs = launchspeedfull[dir][0];
               ys = launchspeedfull[dir][1];
               _parent.detractor = false;
               gotoAndPlay("fall" + type + dir);
            }
            else
            {
               deptherised = false;
               currently = "falling";
               xs = launchspeedhalf[dir][0];
               ys = launchspeedhalf[dir][1];
               gotoAndPlay("fall" + type + dir);
            }
         }
         else if(upsquare && longsquare)
         {
            gotoAndStop(type);
            _parent.clonk.gotoAndPlay("clonk");
         }
         else if(!upsquare && !longsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedroll[dir][0];
            ys = launchspeedroll[dir][1];
            gotoAndPlay("fall" + type + dir);
         }
         else if(!upsquare && longsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedhalf.left[0];
            ys = launchspeedhalf.left[1];
            dir = "left";
            gotoAndStop("falllongleft");
            play();
         }
         else if(upsquare && !longsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedhalf.right[0];
            ys = launchspeedhalf.right[1];
            dir = "right";
            gotoAndStop("falllongright");
            play();
         }
      }
      if(type == "far")
      {
         if(dir == "up" || dir == "down")
         {
            if(upsquare && farsquare)
            {
               gotoAndStop(type);
            }
            else if(!upsquare && !farsquare)
            {
               deptherised = false;
               currently = "falling";
               xs = launchspeedfull[dir][0];
               ys = launchspeedfull[dir][1];
               _parent.detractor = false;
               gotoAndPlay("fall" + type + dir);
            }
            else
            {
               deptherised = false;
               currently = "falling";
               xs = launchspeedhalf[dir][0];
               ys = launchspeedhalf[dir][1];
               gotoAndPlay("fall" + type + dir);
            }
         }
         else if(upsquare && farsquare)
         {
            gotoAndStop(type);
         }
         else if(!upsquare && !farsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedroll[dir][0];
            ys = launchspeedroll[dir][1];
            gotoAndPlay("fall" + type + dir);
         }
         else if(!upsquare && farsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedhalf.down[0];
            ys = launchspeedhalf.down[1];
            dir = "down";
            gotoAndStop("fallfardown");
            play();
         }
         else if(upsquare && !farsquare)
         {
            deptherised = false;
            currently = "falling";
            xs = launchspeedhalf.up[0];
            ys = launchspeedhalf.up[1];
            dir = "up";
            gotoAndStop("fallfarup");
            play();
         }
      }
      if(type == "up")
      {
         if(upsquare)
         {
            gotoAndStop(type);
         }
         else
         {
            deptherised = false;
            currently = "falling";
            _parent.detractor = false;
            xs = launchspeedtall[dir][0];
            ys = launchspeedtall[dir][1];
            gotoAndPlay("fall" + type + dir);
         }
      }
      if(_parent.levels[level][yp].charAt(xp) == "e" && type == "up")
      {
         gotoAndStop("end");
         play();
      }
      else if(_parent.levels[level][yp].charAt(xp) == "v" && type == "up")
      {
         gotoAndStop("split");
         play();
      }
      else if(_parent.levels[level][yp].charAt(xp) == "f" && type == "up")
      {
         gotoAndStop("fallsquare");
         play();
         _parent["stone" + xp + "," + yp].play();
         deptherised = false;
         currently = "falling";
         _parent.detractor = false;
         xs = 0;
         ys = 0;
      }
      if(buttoncheck)
      {
         h = 0;
         while(h < 2)
         {
            xp3 = xp;
            yp3 = yp;
            if(type == "far" && h == 1)
            {
               yp3--;
            }
            else if(type == "long" && h == 1)
            {
               xp3++;
            }
            else if(type == "up" && h == 1)
            {
               break;
            }
            if(_parent.levels[level][yp3].charAt(xp3) == "s")
            {
               _parent.clonk.gotoAndPlay("smallswitch");
            }
            if(_parent.levels[level][yp3].charAt(xp3) == "h" && type == "up")
            {
               _parent.clonk.gotoAndPlay("bigswitch");
            }
            if(_parent.levels[level][yp3].charAt(xp3) == "s" || _parent.levels[level][yp3].charAt(xp3) == "h" && type == "up")
            {
               g = 0;
               while(g < _parent.levels[level][11]["swatch" + xp3 + "" + yp3].length)
               {
                  tempathing = _parent.levels[level][11]["swatch" + xp3 + "" + yp3][g];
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
            h++;
         }
         if(type == "up")
         {
            if(uptype == "stone")
            {
               _parent.clonk.gotoAndPlay("clonk");
            }
            else if(uptype == "metal")
            {
               _parent.clonk.gotoAndPlay("metal");
            }
            else if(uptype == "hollow")
            {
               _parent.clonk.gotoAndPlay("hollow");
            }
         }
         else if(type == "long")
         {
            if(uptype == "stone" && longtype == "stone")
            {
               _parent.clonk.gotoAndPlay("clonk");
            }
            else if(uptype == "metal" && longtype == "metal")
            {
               _parent.clonk.gotoAndPlay("metal");
            }
            else if(uptype == "hollow" && longtype == "hollow")
            {
               _parent.clonk.gotoAndPlay("hollow");
            }
            else
            {
               if(uptype == "stone")
               {
                  _parent.clonk.gotoAndPlay("half");
               }
               else if(uptype == "metal")
               {
                  _parent.clonk.gotoAndPlay("halfmetal");
               }
               else if(uptype == "hollow")
               {
                  _parent.clonk.gotoAndPlay("hollow");
               }
               if(longtype == "stone")
               {
                  _parent.clonk2.gotoAndPlay("half");
               }
               else if(longtype == "metal")
               {
                  _parent.clonk2.gotoAndPlay("halfmetal");
               }
               else if(longtype == "hollow")
               {
                  _parent.clonk2.gotoAndPlay("hollow");
               }
            }
         }
         else if(type == "far")
         {
            if(uptype == "stone" && fartype == "stone")
            {
               _parent.clonk.gotoAndPlay("clonk");
            }
            else if(uptype == "metal" && fartype == "metal")
            {
               _parent.clonk.gotoAndPlay("metal");
            }
            else if(uptype == "hollow" && fartype == "hollow")
            {
               _parent.clonk.gotoAndPlay("hollow");
            }
            else
            {
               if(uptype == "stone")
               {
                  _parent.clonk.gotoAndPlay("half");
               }
               else if(uptype == "metal")
               {
                  _parent.clonk.gotoAndPlay("halfmetal");
               }
               else if(uptype == "hollow")
               {
                  _parent.clonk.gotoAndPlay("hollow");
               }
               if(fartype == "stone")
               {
                  _parent.clonk2.gotoAndPlay("half");
               }
               else if(fartype == "metal")
               {
                  _parent.clonk2.gotoAndPlay("halfmetal");
               }
               else if(fartype == "hollow")
               {
                  _parent.clonk2.gotoAndPlay("hollow");
               }
            }
         }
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
            if(dir == "up" && _parent.detractor)
            {
               yp2--;
            }
            else if(dir == "down" && _parent.detractor)
            {
               yp2++;
            }
            else if(dir == "left" && _parent.detractor)
            {
               xp2--;
            }
            if(ypp > yp2 || xpp < xp2)
            {
               _parent["stone" + xpp + "," + ypp].swapDepths(_parent["stone" + xpp + "," + ypp].getDepth() + 200);
            }
            xpp--;
         }
         ypp++;
      }
   };
   _parent.detractor = true;
   reposition();
}
