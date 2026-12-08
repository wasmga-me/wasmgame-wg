class World extends MovieClip
{
   var BeginLevel;
   var EndLevel;
   var StopScreen;
   var bLevel;
   var interval;
   var isPaused;
   var myBeginLevel;
   var myCompliteLevel;
   var myFild;
   var myGameOver;
   var myListener;
   var myLive;
   var myStatistic;
   var prevPres;
   var levels = new Array();
   var intervalID = new Array();
   function World()
   {
      super();
      this.attachMovie("Fild","myFild",this.getNextHighestDepth());
      this.attachMovie("Live","myLive",this.getNextHighestDepth());
      this.attachMovie("Statistic","myStatistic",this.getNextHighestDepth());
      this.myListener = new Object();
      this.myListener.onKeyDown = this.PressKey;
      Key.addListener(this.myListener);
   }
   function BornWorld()
   {
      this.myFild.BuildFild();
      this.myLive.slowFast = 2;
      this.myLive.SetPax();
      this.AddLive();
      this.AddLive();
      this.AddLive();
      this.myStatistic._x = 0;
      this.myStatistic._y = -25;
      setInterval(this,"Heart",this.interval);
   }
   function BeginGame()
   {
      this.LoadLevel(this.bLevel - 1);
   }
   function PressKey()
   {
      _root.myGame.myWorld.StartLevel();
      _root.myGame.myWorld.CompleteLevel();
   }
   function StepLevel(p)
   {
      this.attachMovie("CompliteLevel","myCompliteLevel",this.getNextHighestDepth());
      var _loc3_ = new Sound();
      _loc3_.attachSound("vinvaw");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this.myCompliteLevel.useHandCursor = false;
      this.myCompliteLevel.progres = p;
      this.myCompliteLevel._x = 275;
      this.myCompliteLevel._y = 170;
      this.myCompliteLevel.onPress = function()
      {
         this._parent.CompleteLevel();
      };
      this.myCompliteLevel.onKeyDown = function()
      {
         this._parent.CompleteLevel();
      };
      _loc3_ = new Sound();
      _loc3_.attachSound("proigr_nachalowav");
      _loc3_.start();
      this.intervalID[this.intervalID.length] = setInterval(this,"AllowEndLevel",1000,this.intervalID.length);
      this.SetPause();
   }
   function AllowEndLevel(iID)
   {
      this.EndLevel = true;
      clearInterval(this.intervalID[iID]);
   }
   function AddLevel(n, dat)
   {
      this.levels[n] = new Level(dat);
   }
   function LoadLevel(n)
   {
      var _loc3_;
      this.ClearGame();
      this.myStatistic.SetNewLevel(n,this.levels[n].progresNeeded,this.levels[n].point);
      _loc3_ = 0;
      while(_loc3_ < this.levels[n].e1)
      {
         this.myLive.SetEnemy("ordinary");
         _loc3_ = _loc3_ + 1;
      }
      _loc3_ = 0;
      while(_loc3_ < this.levels[n].e2)
      {
         this.myLive.SetEnemy("contour");
         _loc3_ = _loc3_ + 1;
      }
      _loc3_ = 0;
      while(_loc3_ < this.levels[n].e3)
      {
         this.myLive.SetEnemy("rear");
         _loc3_ = _loc3_ + 1;
      }
      _loc3_ = 0;
      while(_loc3_ < this.levels[n].e4)
      {
         this.myLive.SetEnemy("great");
         _loc3_ = _loc3_ + 1;
      }
      this.myLive.normalizeEnemyPozition();
      this.myLive.myPaxon.myPacman._alpha = 100;
      this.BeginLevel = true;
      this._parent.gameSound.stop();
      this.attachMovie("BeginLevel","myBeginLevel",this.getNextHighestDepth());
      var _loc5_ = new Sound();
      _loc5_.attachSound("proigr_nachalowav");
      if(_root.myGame.soundOn)
      {
         if(n < 1)
         {
            _loc5_.start();
         }
      }
      this.myBeginLevel.useHandCursor = false;
      this.myBeginLevel.onPress = function()
      {
         this._parent.StartLevel();
      };
      n = n + 1;
      this.myBeginLevel.level = n >= 10 ? n : "0" + n;
      this.myBeginLevel._x = 275;
      this.myBeginLevel._y = 170;
      this.SetPause();
   }
   function StartLevel()
   {
      if(this.BeginLevel)
      {
         this._parent.gameSound.play(0,999999);
         this.myBeginLevel.removeMovieClip();
         this.BeginLevel = false;
         this.SetPlay();
      }
   }
   function CompleteLevel()
   {
      if(this.EndLevel)
      {
         this.myCompliteLevel.removeMovieClip();
         this.EndLevel = false;
         this.AddLive();
         if(this.myStatistic.level < 21)
         {
            this.LoadLevel(this.myStatistic.level + 1);
         }
         else
         {
            this.LoadLevel(1);
         }
         this.SetPlay();
      }
   }
   function ClearGame()
   {
      while(this.intervalID.length > 0)
      {
         clearInterval(this.intervalID.shift());
      }
      this.myFild.Clear();
      this.myLive.Clear();
   }
   function Heart()
   {
      var _loc2_;
      _loc2_ = this._parent.GetPressed();
      if(!this.StopScreen and !this.BeginLevel and !this.EndLevel)
      {
         if(_loc2_ == "pause" and this.prevPres != "pause")
         {
            this.isPaused = !this.isPaused;
         }
         else if(!this.isPaused and _loc2_ != "pause")
         {
            this.myLive.Heart(_loc2_ != "mouseLeft" ? _loc2_ : "nothing");
            this.myFild.Heart();
         }
      }
      this.prevPres = _loc2_;
   }
   function NormalizePos(pos, hor, rot)
   {
      return this.myFild.NormalizePos(pos,hor,rot);
   }
   function limitPos(pos, hor)
   {
      return this.myFild.limitPos(pos,hor);
   }
   function DrawLine(bPos, ePos, nPos, hor)
   {
      this.myFild.DrawLine(bPos,ePos,nPos,hor);
   }
   function PutRandom(m, w)
   {
      this.myFild.PutRandom(m,w);
   }
   function BoomTest(e)
   {
      this.myFild.BoomTest(e);
   }
   function GameOver()
   {
      this.StopScreen = true;
      this._parent.gameSound.stop();
      this.attachMovie("GameOver","myGameOver",this.getNextHighestDepth());
      this.myGameOver._x = 0;
      this.myGameOver._y = -25;
   }
   function NewContinue()
   {
      this.StopScreen = false;
      this.myGameOver.removeMovieClip();
      this.AddLive();
      this.AddLive();
      this.AddLive();
      this.AddLive();
      this.myStatistic.score = 0;
      this.LoadLevel(this.myStatistic.level);
   }
   function AddBonus(c)
   {
      this.myFild.AddBonus(c);
   }
   function AddProgres(n)
   {
      this.myStatistic.AddProgres(n);
   }
   function DelProgres()
   {
      this.myStatistic.DelProgres();
   }
   function AddLive()
   {
      this.myStatistic.AddLive();
   }
   function DelLive()
   {
      this.myStatistic.DelLive();
   }
   function SetPlay()
   {
      if(!this.StopScreen)
      {
         this.isPaused = false;
      }
   }
   function SetPause()
   {
      if(!this.StopScreen)
      {
         this.isPaused = true;
      }
   }
   function SetCellDimension(w, h)
   {
      this.myFild.SetCellDimension(w,h);
   }
   function SetFildDimension(w, h)
   {
      this.myFild.SetFildDimension(w,h);
   }
   function SetPaxSpeed(s)
   {
      this.myLive.SetPaxSpeed(s);
   }
   function SetPaxDimension(w, h)
   {
      this.myLive.SetPaxDimension(w,h);
   }
   function SetPaxCondition(c)
   {
      this.myLive.SetPaxCondition(c);
   }
   function SetEnemySpeed(s, m, p, k)
   {
      this.myLive.SetEnemySpeed(int(s),int(m),int(p),k);
   }
   function SetEnemyDimension(w, h, k)
   {
      this.myLive.SetEnemyDimension(w,h,k);
   }
   function SetFullFild(s)
   {
      this.myStatistic.SetFullFild(s);
   }
   function GetCellCondition(c, r)
   {
      return this.myFild.GetCellCondition(c,r);
   }
   function GetEnemys()
   {
      return this.myLive.GetEnemys();
   }
}
