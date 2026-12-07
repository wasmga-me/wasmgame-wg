class Game extends MovieClip
{
   var gameSound;
   var isGame;
   var myBeginScreen;
   var myWorld;
   var prop;
   var soundOn;
   function Game()
   {
      super();
      this.attachMovie("World","myWorld",this.getNextHighestDepth());
      this.myWorld._visible = false;
      _root.btn_sound.swapDepths(10000);
      _root.btn_sound._visible = true;
      this.myWorld._x = 3;
      this.myWorld._y = 24;
   }
   function ReadProperties(cradle)
   {
      var _loc3_;
      var _loc2_;
      this.prop = cradle;
      _loc3_ = cradle.firstChild.childNodes[0];
      this.myWorld.SetCellDimension(_loc3_.attributes.cellWidth,_loc3_.attributes.cellHeigth);
      this.myWorld.SetFildDimension(_loc3_.attributes.columns,_loc3_.attributes.rows);
      _loc3_ = cradle.firstChild.childNodes[1];
      this.myWorld.SetPaxSpeed(_loc3_.attributes.speed);
      this.myWorld.SetPaxDimension(_loc3_.attributes.mWidth,_loc3_.attributes.mHeight);
      _loc3_ = cradle.firstChild.childNodes[2].childNodes[0];
      this.myWorld.SetEnemySpeed(_loc3_.attributes.speed,_loc3_.attributes.mass,_loc3_.attributes.point,"ordinary");
      this.myWorld.SetEnemyDimension(_loc3_.attributes.mWidth,_loc3_.attributes.mHeight,"ordinary");
      _loc3_ = cradle.firstChild.childNodes[2].childNodes[1];
      this.myWorld.SetEnemySpeed(_loc3_.attributes.speed,_loc3_.attributes.mass,_loc3_.attributes.point,"rear");
      this.myWorld.SetEnemyDimension(_loc3_.attributes.mWidth,_loc3_.attributes.mHeight,"rear");
      _loc3_ = cradle.firstChild.childNodes[2].childNodes[2];
      this.myWorld.SetEnemySpeed(_loc3_.attributes.speed,_loc3_.attributes.mass,_loc3_.attributes.point,"great");
      this.myWorld.SetEnemyDimension(_loc3_.attributes.mWidth,_loc3_.attributes.mHeight,"great");
      _loc3_ = cradle.firstChild.childNodes[2].childNodes[3];
      this.myWorld.SetEnemySpeed(_loc3_.attributes.speed,_loc3_.attributes.mass,_loc3_.attributes.point,"contour");
      this.myWorld.SetEnemyDimension(_loc3_.attributes.mWidth,_loc3_.attributes.mHeight,"contour");
      _loc3_ = cradle.firstChild.childNodes[3];
      this.myWorld.myFild.lineSpeed = int(_loc3_.attributes.speed);
      _loc2_ = 0;
      while(_loc2_ < 21)
      {
         this.myWorld.AddLevel(_loc2_,cradle.firstChild.childNodes[4].childNodes[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      _loc3_ = cradle.firstChild.childNodes[5];
      this.myWorld.bLevel = int(_loc3_.attributes.number);
      _loc3_ = cradle.firstChild.childNodes[6];
      this.myWorld.speedK = Number(_loc3_.attributes.k);
      _loc3_ = cradle.firstChild.childNodes[7];
      this.myWorld.myLive.bonusTime = Number(_loc3_.attributes.bonusTime);
      this.myWorld.myStatistic.bonusStep = Number(_loc3_.attributes.step);
      this.myWorld.myStatistic.bonusSteplive = Number(_loc3_.attributes.steplive);
      _loc2_ = 0;
      while(_loc2_ < 5)
      {
         this.myWorld.myStatistic.AddBonusKind(_loc3_.childNodes[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      _loc3_ = cradle.firstChild.childNodes[8];
      this.myWorld.interval = int(_loc3_.attributes.v);
   }
   function StopSound()
   {
      this.soundOn = false;
      this.gameSound.stop();
   }
   function PlaySound()
   {
      if(!this.soundOn)
      {
         this.soundOn = true;
         this.gameSound.start(0,999999);
      }
   }
   function BornGame()
   {
      this.soundOn = false;
      this.isGame = false;
      this.myWorld.BornWorld();
      this.gameSound = new Sound();
      this.gameSound.attachSound("menu_x_1wav");
      this.PlaySound();
   }
   function BeginGame()
   {
      this.myBeginScreen._visible = false;
      this.myWorld._visible = true;
      this.isGame = true;
      this.myWorld.BeginGame();
   }
   function stripWhitespaceDoublePass(XMLnode)
   {
      var _loc3_ = 0;
      var _loc2_;
      var _loc5_;
      while(_loc3_ < XMLnode.childNodes.length)
      {
         if(XMLnode.childNodes[_loc3_].nodeType == 3)
         {
            _loc2_ = 0;
            _loc5_ = true;
            _loc2_ = 0;
            while(_loc2_ < XMLnode.childNodes[_loc3_].nodeValue.length)
            {
               if(XMLnode.childNodes[_loc3_].nodeValue.charCodeAt(_loc2_) > 32)
               {
                  _loc5_ = false;
                  break;
               }
               _loc2_ = _loc2_ + 1;
            }
            if(_loc5_)
            {
               XMLnode.childNodes[_loc3_].removeNode();
            }
         }
         _loc3_ = _loc3_ + 1;
      }
      var _loc6_ = 0;
      while(_loc6_ < XMLnode.childNodes.length)
      {
         this.stripWhitespaceDoublePass(XMLnode.childNodes[_loc6_]);
         _loc6_ = _loc6_ + 1;
      }
   }
   function GetPressed()
   {
      var _loc2_ = "nothing";
      if(Key.isDown(1))
      {
         _loc2_ = "mouseLeft";
      }
      if(Key.isDown(39))
      {
         _loc2_ = "right";
      }
      if(Key.isDown(37))
      {
         _loc2_ = "left";
      }
      if(Key.isDown(38))
      {
         _loc2_ = "up";
      }
      if(Key.isDown(40))
      {
         _loc2_ = "down";
      }
      if(!Key.isDown(32))
      {
      }
      if(this.isGame)
      {
         return _loc2_;
      }
      return "nothing";
   }
}
