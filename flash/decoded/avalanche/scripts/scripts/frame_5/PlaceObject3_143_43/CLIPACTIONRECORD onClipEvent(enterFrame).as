onClipEvent(enterFrame){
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
   if(_global.gpause != true)
   {
      if(dead == true)
      {
         deathcnt++;
         if(deathcnt > 70)
         {
            _Y = 200;
            dscreen = true;
            _root.water._visible = false;
            _root.vcam._y = 200 + deathscroll;
            if(_root.gd._y - _root.gd._height < 50 + deathscroll)
            {
               deathscroll -= 0.5;
            }
            if(shrunk != true)
            {
               shrunk = true;
               _root.gd._height *= 200 / _root.gd._width;
               _root.gd._width = 200;
               _root.gd._alpha = 100;
            }
            _root.gd._x = _root.gd._width / 2;
            _root.falling._visible = false;
            _root.filler._visible = false;
         }
      }
      _root.vcam.ccc = - (_root.gd._y - _root.gd._height);
      if(dead == true)
      {
         if(highest < 200)
         {
            _root.dscreen.dood.gotoAndStop(2);
         }
         if(highest >= 200 and highest < 400)
         {
            _root.dscreen.dood.gotoAndStop(3);
         }
         if(highest >= 400)
         {
            _root.dscreen.dood.gotoAndStop(1);
         }
         if(popin != true)
         {
            popin = true;
            gotoAndStop(7);
         }
         if(popnow == true)
         {
            if(dplonce != true)
            {
               dplonce = true;
               _root.gameSong.stop();
               _root.death.start(0,0);
               _root.death.setVolume(50);
            }
            while(kabcnt < dboom)
            {
               _root.attachMovie("explode","ex" + _global.dubs,_global.dubs);
               _root["ex" + _global.dubs]._x = _X;
               _root["ex" + _global.dubs]._y = _Y + _height / 2;
               _root["ex" + _global.dubs].colour = "0x" + random(999999);
               drot += 360 / dboom * 2;
               _root["ex" + _global.dubs]._rotation = drot;
               _global.dubs++;
               kabcnt++;
            }
         }
      }
      if(dead != true)
      {
         if(Key.isDown(37))
         {
            _rotation = -10;
         }
         if(Key.isDown(39))
         {
            _rotation = 10;
         }
         if(!Key.isDown(39) and !Key.isDown(37) or Key.isDown(39) and Key.isDown(37) or wallj == true)
         {
            _rotation = 0;
         }
      }
      dcnt++;
      if(dcnt >= dtime and dead != true)
      {
         dcnt = 0;
         dtime = dbase + random(drand + 1);
         cho = random(2);
         if(_global.difficulty == 3)
         {
            cho = random(10);
            if(cho == 0)
            {
               cho = 1;
            }
            else
            {
               cho = 0;
            }
         }
         if(cho == 0)
         {
            _root.falling.attachMovie("block","bl" + _global.dubs,_global.dubs);
         }
         else
         {
            _root.falling.attachMovie("blockbig","bl" + _global.dubs,_global.dubs);
         }
         _root.falling["bl" + _global.dubs]._x = random(500) + 25 - _root.falling._x;
         fa = _Y - 400 - _root.falling._y;
         fb = _root.gd._y - _root.gd._height - 700 - _root.falling._y;
         if(fa < fb)
         {
            fy = fa;
         }
         else
         {
            fy = fb;
         }
         _root.falling["bl" + _global.dubs]._y = fy;
         _root.falling["bl" + _global.dubs].bcod.colour = "0x" + random(999999);
         _root.falling["bl" + _global.dubs].dspeed = blspeed + random(3) - 1;
         _root.falling["bl" + _global.dubs].nums = _global.dubs;
         _global.dubs++;
      }
      if(dead != true)
      {
         _root.vcam._y = _Y - 25;
         _X = _X + hmov;
         _Y = _Y + vmov;
         _Y = _Y + vmovb;
         if(_X < 0)
         {
            _X = 550;
         }
         if(_X > 550)
         {
            _X = 0;
         }
         hmov *= 0.8;
         hmov = int(hmov * 10) / 10;
         vmovb *= 0.9;
         vmovb = int(vmovb * 10) / 10;
         if(!_root.gd.hitTest(_X,_Y + _height / 2,true) and !_root.falling.hitTest(_X,_Y + _height / 2,true))
         {
            vmov += 1.5;
         }
         if(hmov > speed)
         {
            hmov = speed;
         }
         if(hmov < - speed)
         {
            hmov = - speed;
         }
         if(vmov > termv)
         {
            vmov = termv;
         }
         while(_root.gd.hitTest(_X,_Y + (_height / 2 - offset - 1),true))
         {
            _Y--;
            vmov = 0;
         }
         while(_root.falling.hitTest(_X,_Y + (_height / 2 - offset - 1),true))
         {
            _Y--;
         }
         while(_root.gd.hitTest(_X,_Y - (_height / 2 - offset),true))
         {
            _Y++;
            vmov = blspeed + 2;
         }
         while(_root.falling.hitTest(_X,_Y - (_height / 2 - offset),true))
         {
            _Y++;
            vmov = blspeed + 1;
         }
         while(_root.gd.hitTest(_X + _width / 2,_Y,true))
         {
            _X--;
         }
         while(_root.gd.hitTest(_X - (_width / 2 - offset),_Y,true))
         {
            _X++;
         }
         while(_root.falling.hitTest(_X + _width / 2,_Y,true))
         {
            _X--;
         }
         while(_root.falling.hitTest(_X - (_width / 2 - offset),_Y,true))
         {
            _X++;
         }
      }
      if(_root.gd.hitTest(_X,_Y + _height / 2,true) or _root.gd.hitTest(_X - _width / 2 + 5,_Y + _height / 2,true) or _root.gd.hitTest(_X + _width / 2 - 5,_Y + _height / 2,true) or _root.falling.hitTest(_X,_Y + _height / 2 + 7,true) or _root.falling.hitTest(_X - _width / 2 + 5,_Y + _height / 2 + 7,true) or _root.falling.hitTest(_X + _width / 2 - 5,_Y + _height / 2 + 7,true))
      {
         airborne = false;
      }
      else
      {
         airborne = true;
      }
      climb = int((- _Y + 306.9) / 10);
      if(climb > highest)
      {
         highest = climb;
         _root.score = highest;
      }
      if(highest > 150 and highest < 350)
      {
         _global.difficulty = 1;
      }
      if(highest >= 350)
      {
         _global.difficulty = 2;
      }
      _root.vcam.aaa = highest + "ft";
      _root.vcam.bbb = climb + "ft";
      if(dead != true)
      {
         if(Key.isDown(38) and airborne == false and nodblj == true)
         {
            _Y = _Y + 1.5;
            hmov *= 0.5;
            if(dir == 1)
            {
               gotoAndStop(3);
            }
            if(dir == -1)
            {
               gotoAndStop(4);
            }
         }
      }
      if(!Key.isDown(38))
      {
         nodblj = true;
      }
      if(_root.gd.hitTest(_X + _width / 2 + 1,_Y,true) or _root.gd.hitTest(_X - _width / 2 - 1,_Y,true) or _root.falling.hitTest(_X + _width / 2 + 1,_Y,true) or _root.falling.hitTest(_X - _width / 2 - 1,_Y,true))
      {
         if(Key.isDown(37) and vmov > 0 or Key.isDown(39) and vmov > 0)
         {
            wallj = true;
            if(dead != true and wjing != true)
            {
               if(dir == 1 and airborne == true)
               {
                  gotoAndStop(5);
               }
               if(dir == -1 and airborne == true)
               {
                  gotoAndStop(6);
               }
            }
            if(_root.gd.hitTest(_X + _width / 2 + 1,_Y,true))
            {
               wjdir = -1;
            }
            if(_root.falling.hitTest(_X + _width / 2 + 1,_Y,true))
            {
               wjdir = -1;
            }
            if(_root.gd.hitTest(_X - _width / 2 - 1,_Y,true))
            {
               wjdir = 1;
            }
            if(_root.falling.hitTest(_X - _width / 2 - 1,_Y,true))
            {
               wjdir = 1;
            }
            if(vmov > wallspeed)
            {
               vmov *= 0.5;
            }
         }
         else
         {
            wallj = false;
         }
      }
      else
      {
         wallj = false;
      }
      if(this._currentframe == 5 and wallj == false or this._currentframe == 6 and wallj == false)
      {
         gotoAndStop(1);
      }
      if(Key.isDown(38) and wallj == true and airborne == true and nodblj == true and wjing != true)
      {
         nodblj = false;
         wjing = true;
         if(Key.isDown(39) or Key.isDown(37))
         {
            if(wjdir == 1)
            {
               gotoAndStop(8);
            }
            else
            {
               gotoAndStop(9);
            }
         }
      }
      if(Key.isDown(37))
      {
         hmov -= 2.25;
         dir = -1;
      }
      if(Key.isDown(39))
      {
         hmov += 2.25;
         dir = 1;
      }
   }
   if(Key.isDown(80) and nodblpau != true)
   {
      nodblpau = true;
      if(_global.gpause != true)
      {
         _global.gpause = true;
         _root.vcam.paussc._visible = true;
      }
      else
      {
         _global.gpause = false;
         _root.vcam.paussc._visible = false;
      }
   }
   if(!Key.isDown(80))
   {
      nodblpau = false;
   }
}
