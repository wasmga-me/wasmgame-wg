class Level extends Observable
{
   var allTiles;
   var backGround;
   var creatures;
   var drops;
   var foreGround;
   var gameObjs;
   var gameObjs_clips;
   var i;
   var midGround;
   var player_mc;
   var splashID;
   var thisBG_mc;
   var thisGame;
   var thisPlayer;
   var thisSky_mc;
   var tileCount;
   var time;
   var util;
   static var leftBound = -1650;
   static var rightBound = 1650;
   var skyCount = 0;
   function Level(targetGame, bgName)
   {
      super();
      this.thisGame = targetGame;
      this.thisPlayer = this.thisGame.player;
      this.player_mc = this.thisGame.player.get_clip();
      this.time = new Date();
      this.util = new Util();
      this.allTiles = new Array();
      this.drops = new Array();
      this.foreGround = new Array();
      this.backGround = new Array();
      this.midGround = new Array();
      this.gameObjs = new Array();
      this.gameObjs_clips = new Array();
      this.addBG(this.thisGame.get_clip(),bgName);
      var _loc3_ = this.thisBG_mc.createEmptyMovieClip("drops_mc",this.thisBG_mc.getNextHighestDepth());
      this.thisBG_mc.swapDepths(this.player_mc);
      this.thisBG_mc.createEmptyMovieClip("sparkles_mc",this.thisBG_mc.getNextHighestDepth());
      this.thisBG_mc.createEmptyMovieClip("fireworks_mc",this.thisBG_mc.getNextHighestDepth());
   }
   function scrollTiles(toScroll, xSpeed, ySpeed)
   {
      this.i = 0;
      while(this.i < toScroll.length)
      {
         toScroll[this.i]._x -= xSpeed;
         if(toScroll[this.i]._x > rightBound)
         {
            toScroll[this.i]._x = leftBound;
         }
         if(toScroll[this.i]._x < leftBound)
         {
            toScroll[this.i]._x = rightBound;
         }
         this.i++;
      }
   }
   function get_clip()
   {
      return this.thisBG_mc;
   }
   function scrollLevel(xSpeed, ySpeed)
   {
      this.thisBG_mc._y -= ySpeed;
      this.scrollTiles(this.foreGround,xSpeed,ySpeed);
      this.scrollTiles(this.midGround,xSpeed / 2,ySpeed);
      this.scrollTiles(this.backGround,xSpeed / 15,ySpeed);
      this.scrollTiles(this.gameObjs_clips,xSpeed,ySpeed);
      this.thisBG_mc.drops_mc._x -= xSpeed;
      this.thisBG_mc.sparkles_mc._x -= xSpeed;
      this.thisBG_mc.fireworks_mc._x -= xSpeed;
      var _loc2_ = 0;
      while(_loc2_ < this.gameObjs.length)
      {
         this.gameObjs[_loc2_].update();
         _loc2_ = _loc2_ + 1;
      }
      if(this.player_mc._y > Stage.height / 2)
      {
         this.player_mc._y--;
         this.thisBG_mc._y--;
      }
      if(this.player_mc._y < Stage.height / 2)
      {
         this.player_mc._y++;
         this.thisBG_mc._y++;
      }
   }
   function getTop()
   {
      var _loc2_ = new Object();
      _loc2_.x = 0;
      _loc2_.y = this.thisBG_mc.surface_mc._y;
      this.thisBG_mc.localToGlobal(_loc2_);
      return _loc2_.y;
   }
   function getBottom()
   {
      var _loc2_ = new Object();
      _loc2_.x = 0;
      _loc2_.y = this.thisBG_mc.floor_mc._y;
      this.thisBG_mc.localToGlobal(_loc2_);
      return _loc2_.y;
   }
   function getObjs()
   {
      return this.gameObjs;
   }
   function darken(mc)
   {
      var _loc2_ = this.time.getHours();
      var _loc3_;
      var _loc5_;
      var _loc4_;
      if(_loc2_ > 17 || _loc2_ <= 5)
      {
         if(_loc2_ > 17 && _loc2_ < 21)
         {
            _loc3_ = -50;
         }
         else if(_loc2_ >= 21 || _loc2_ <= 5)
         {
            _loc3_ = -70;
         }
         _loc5_ = [1,0,0,0,_loc3_,0,1,0,0,_loc3_,0,0,1,0,_loc3_,0,0,0,1,0];
         _loc4_ = new flash.filters.ColorMatrixFilter(_loc5_);
         mc.filters = [_loc4_];
      }
   }
   function addTile(tileArray, xPos, yPos, tileName)
   {
      var _loc2_ = this.thisBG_mc.attachMovie(tileName,tileName + this.tileCount + "_mc",this.thisBG_mc.getNextHighestDepth());
      _loc2_._x = xPos;
      _loc2_._y = yPos;
      if(tileName != "seagull")
      {
         _loc2_.cacheAsBitmap = true;
      }
      this.tileCount++;
      tileArray.push(_loc2_);
      var _loc4_ = this.time.getHours();
      if(tileName == "waves")
      {
         this.darken(_loc2_);
      }
   }
   function addClouds(quantity, areaX, areaY, xPos, yPos)
   {
      this.i = 0;
      var _loc4_;
      var _loc2_;
      var _loc3_;
      while(this.i < quantity)
      {
         _loc4_ = this.util.randomNum(0,3);
         _loc2_ = this.util.randomNum(- areaX,areaX);
         _loc3_ = this.util.randomNum(0,2);
         if(_loc3_ == 1)
         {
            _loc2_ = - _loc2_;
         }
         this.addTile(this.midGround,xPos + _loc2_,yPos + this.util.randomNum(- areaY,areaY),"cloud" + _loc4_);
         this.i++;
      }
   }
   function addGulls(quantity, areaX, areaY, xPos, yPos)
   {
      this.i = 0;
      while(this.i < quantity)
      {
         this.addTile(this.creatures,xPos + this.util.randomNum(- areaX,areaX),yPos + this.util.randomNum(- areaY,areaY),"seagull");
         this.i++;
      }
   }
   function addFish(quantity, areaX, areaY, xPos, yPos)
   {
      this.i = 0;
      var _loc2_;
      while(this.i < quantity)
      {
         _loc2_ = new Fish(this.thisBG_mc,"c" + this.util.randomNum(1,1),"c_" + this.i,xPos + this.util.randomNum(- areaX,areaX),yPos + this.util.randomNum(- areaY,areaY),0.3,0,0,0,50,this.thisPlayer,this,this.thisGame);
         this.gameObjs.push(_loc2_);
         this.gameObjs_clips.push(_loc2_.thisClip_mc);
         this.i++;
      }
   }
   function splash(xPos, yPos, amount)
   {
      var _loc4_ = 1;
      var _loc6_ = new Object();
      _loc6_.x = xPos;
      _loc6_.y = yPos;
      this.thisBG_mc.drops_mc.globalToLocal(_loc6_);
      var _loc7_ = this.thisBG_mc.drops_mc.attachMovie("water_drop1","water_drop" + this.i,this.thisBG_mc.drops_mc.getNextHighestDepth());
      this.darken(_loc7_);
      this.i = 0;
      var _loc2_;
      var _loc3_;
      while(this.i < amount)
      {
         _loc2_ = _loc7_.duplicateMovieClip("water_drop" + this.i,this.thisBG_mc.drops_mc.getNextHighestDepth());
         this.darken(_loc2_);
         _loc2_.vx = _loc4_ * (Math.random() + amount / 200);
         _loc2_.vy = this.util.randomNum(0,5) * (- Math.random()) - amount / 8;
         _loc3_ = this.util.randomNum(40,70);
         _loc2_._xscale = _loc3_;
         _loc2_._yscale = _loc3_;
         _loc2_._alpha = _loc3_;
         _loc2_._x = _loc6_.x;
         _loc2_._y = this.thisBG_mc.surface_mc._y;
         _loc2_.cacheAsBitmap = true;
         if(_loc4_ == -1)
         {
            _loc4_ = 1;
         }
         else
         {
            _loc4_ = -1;
         }
         this.drops.push(_loc2_);
         this.i++;
      }
      _loc7_.removeMovieClip();
      clearInterval(this.splashID);
      this.splashID = setInterval(this,"moveDrops",31,this.drops);
   }
   function moveDrops(dropArray)
   {
      this.i = 0;
      while(this.i < dropArray.length)
      {
         if(dropArray[this.i]._y <= this.thisBG_mc.surface_mc._y)
         {
            dropArray[this.i].vy += this.thisGame.GRAVITY;
            this.moveDrop(dropArray[this.i]);
         }
         else
         {
            dropArray[this.i].vx = 0;
            dropArray[this.i].vy = 0;
            dropArray[this.i].removeMovieClip();
            dropArray.splice(this.i,1);
         }
         this.i++;
      }
      if(dropArray.length == 0)
      {
         clearInterval(this.splashID);
      }
   }
   function moveDrop(drop_mc)
   {
      drop_mc._x += drop_mc.vx;
      drop_mc._y += drop_mc.vy;
   }
   function updateBG()
   {
      var _loc2_ = this.time.getHours();
      var _loc6_ = this.time.getMinutes() <= 9 ? "0" + this.time.getMinutes() : this.time.getMinutes();
      var _loc7_ = _loc2_ + _loc6_;
      var _loc4_ = "sunny_sky";
      if(_loc2_ > 5 && _loc2_ <= 11)
      {
         _loc4_ = "morning_sky";
      }
      else if(_loc2_ > 17 && _loc2_ < 21)
      {
         _loc4_ = "evening_sky";
      }
      else if(_loc2_ >= 21 || _loc2_ <= 5)
      {
         _loc4_ = "night_sky";
      }
      this.darken(this.thisBG_mc.water_mc);
      var _loc3_ = this.thisSky_mc;
      var _loc5_ = this.thisBG_mc.attachMovie(_loc4_,"sky_mc" + _loc3_.getDepth(),this.thisBG_mc.getNextHighestDepth());
      _loc5_._y = _loc3_._y;
      _loc5_.cacheAsBitmap = true;
      _loc3_.removeMovieClip();
      _loc3_._visible = false;
      false;
      this.thisSky_mc = _loc5_;
      this.thisBG_mc.water_mc.swapDepths(this.thisSky_mc);
      this.thisBG_mc.water_mc.swapDepths(this.thisBG_mc.floor_mc);
   }
   function addBG(target_mc, bgName)
   {
      this.thisBG_mc = target_mc.attachMovie(bgName,bgName + "_mc",target_mc.getNextHighestDepth());
      this.thisSky_mc = this.thisBG_mc.sky_mc;
      this.midGround.push(this.thisBG_mc.cloud_cover_mc);
      this.updateBG();
      this.addTile(this.foreGround,-1650,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,-1100,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,-550,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,0,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,550,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,1100,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,1650,this.thisBG_mc.surface_mc._y,"waves");
      this.addTile(this.foreGround,leftBound,this.thisBG_mc.floor_mc._y + 1,"floor1");
      this.addTile(this.foreGround,leftBound + 825,this.thisBG_mc.floor_mc._y + 1,"floor0");
      this.addTile(this.foreGround,leftBound + 1650,this.thisBG_mc.floor_mc._y + 1,"floor2");
      this.addTile(this.foreGround,leftBound + 2475,this.thisBG_mc.floor_mc._y + 1,"floor0");
      this.addClouds(this.util.randomNum(5,25),rightBound,300,0,this.thisBG_mc.surface_mc._y - 350);
      this.addGulls(2,rightBound,300,0,this.thisBG_mc.surface_mc._y - 200);
      this.addFish(4,rightBound,300,0,this.thisBG_mc.surface_mc._y + 300);
   }
   function terminate()
   {
      this.thisBG_mc.removeMovieClip();
   }
   function fireworks()
   {
      var _loc4_ = 3;
      var _loc3_ = new Object();
      _loc3_.x = Stage.width / 2;
      _loc3_.y = Stage.height / 2;
      this.thisBG_mc.fireworks_mc.globalToLocal(_loc3_);
      var _loc6_ = new Sound(this.thisBG_mc);
      var _loc5_ = new Sound(this.thisBG_mc);
      _loc5_.attachSound("fireworks.mp3");
      _loc5_.start(10,1);
      _loc6_.attachSound("cheer.wav");
      _loc6_.start(0,1);
      this.i = 0;
      var _loc2_;
      while(this.i < _loc4_)
      {
         _loc2_ = this.thisBG_mc.fireworks_mc.attachMovie("firework_" + this.util.randomNum(1,4),"firework_" + this.i + "_mc",this.thisBG_mc.fireworks_mc.getNextHighestDepth());
         _loc2_._x = _loc3_.x + this.util.randomNum(-150,150);
         _loc2_._y = _loc3_.y + this.util.randomNum(-150,150);
         this.i++;
      }
   }
}
