class Live extends MovieClip
{
   var bonusTime;
   var eContourH;
   var eContourM;
   var eContourP;
   var eContourS;
   var eContourW;
   var eGreatH;
   var eGreatM;
   var eGreatP;
   var eGreatS;
   var eGreatW;
   var eOrdinarH;
   var eOrdinarM;
   var eOrdinarP;
   var eOrdinarS;
   var eOrdinarW;
   var eRearH;
   var eRearM;
   var eRearP;
   var eRearS;
   var eRearW;
   var enemysNumber;
   var isFast;
   var isFreez;
   var isGhostEater;
   var isSlow;
   var moveSound;
   var myPaxon;
   var oldIsMive;
   var paxCondition;
   var paxH;
   var paxSpeed;
   var paxW;
   var prevVector;
   var intervalID = new Array();
   var enemys = new Array();
   function Live()
   {
      super();
      this.enemysNumber = 0;
      this.oldIsMive = false;
      this.moveSound = new Sound();
      this.moveSound.attachSound("pakapaka");
   }
   function FastTime(iID)
   {
      var _loc3_ = new Sound();
      _loc3_.attachSound("zamedl_w_konce_uskoreniya");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this.paxSpeed = int(this.paxSpeed / 2);
      this.isFast = false;
      clearInterval(this.intervalID[iID]);
   }
   function SlowTime(iID)
   {
      var _loc3_ = new Sound();
      _loc3_.attachSound("bonus_zamedl_konez");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this.isSlow = false;
      clearInterval(this.intervalID[iID]);
   }
   function FreezTime(iID)
   {
      var _loc3_ = new Sound();
      _loc3_.attachSound("razmorozka_wragov");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this.isFreez = false;
      clearInterval(this.intervalID[iID]);
   }
   function GhostEaterTime(iID)
   {
      var _loc3_ = new Sound();
      _loc3_.attachSound("privedeniya_smelie");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this.isGhostEater = false;
      clearInterval(this.intervalID[iID]);
   }
   function Heart(b)
   {
      var _loc3_;
      var _loc5_;
      var _loc7_;
      var _loc6_;
      var _loc4_;
      switch(this._parent.myFild.PaxonBonuses(this.myPaxon))
      {
         case "fast":
            if(!this.isFast)
            {
               _loc5_ = new Sound();
               _loc5_.attachSound("uskor_w_nachale_uskor");
               if(_root.myGame.soundOn)
               {
                  _loc5_.start();
               }
               this.paxSpeed *= 2;
               this.isFast = true;
               this.intervalID[this.intervalID.length] = setInterval(this,"FastTime",this.bonusTime,this.intervalID.length);
            }
            this._parent.myStatistic.BonusScore("fast");
            break;
         case "slow":
            if(!this.isSlow)
            {
               _loc7_ = new Sound();
               _loc7_.attachSound("bonus_zamedl_nasalo");
               if(_root.myGame.soundOn)
               {
                  _loc7_.start();
               }
               this.isSlow = true;
               this.intervalID[this.intervalID.length] = setInterval(this,"SlowTime",this.bonusTime,this.intervalID.length);
            }
            this._parent.myStatistic.BonusScore("slow");
            break;
         case "freez":
            if(!this.isFreez)
            {
               _loc6_ = new Sound();
               _loc6_.attachSound("zamorka_wragov");
               if(_root.myGame.soundOn)
               {
                  _loc6_.start();
               }
               this.isFreez = true;
               this.intervalID[this.intervalID.length] = setInterval(this,"FreezTime",this.bonusTime,this.intervalID.length);
            }
            this._parent.myStatistic.BonusScore("freez");
            break;
         case "ghostEater":
            if(!this.isGhostEater)
            {
               _loc4_ = new Sound();
               _loc4_.attachSound("privedeniya_ispug_variant");
               if(_root.myGame.soundOn)
               {
                  _loc4_.start();
               }
               this.isGhostEater = true;
               this.intervalID[this.intervalID.length] = setInterval(this,"GhostEaterTime",this.bonusTime,this.intervalID.length);
            }
            this._parent.myStatistic.BonusScore("ghostEater");
      }
      if(this.isFast)
      {
         this.myPaxon.pacman.gotoAndPlay(this.myPaxon.pacman._currentframe + 1);
      }
      this.MovePax(b);
      _loc3_ = 0;
      while(_loc3_ < this.enemysNumber)
      {
         if(this.enemys[_loc3_]._x > 0)
         {
            this.enemys[_loc3_].Heart();
         }
         _loc3_ = _loc3_ + 1;
      }
      _loc3_ = 0;
      while(_loc3_ < this.enemysNumber)
      {
         if(this.enemys[_loc3_]._x > 0)
         {
            this._parent.BoomTest(this.enemys[_loc3_]);
         }
         _loc3_ = _loc3_ + 1;
      }
      this.EnemyBoomTest();
      _loc3_ = 0;
      while(_loc3_ < this.enemysNumber)
      {
         if(this.enemys[_loc3_]._x > 0)
         {
            this.enemys[_loc3_].Go();
         }
         _loc3_ = _loc3_ + 1;
      }
   }
   function MovePax(d)
   {
      var _loc4_;
      var _loc6_;
      var _loc2_;
      var _loc5_;
      _loc2_ = this._parent.GetCellCondition(this.myPaxon._x,this.myPaxon._y) == "free";
      _loc4_ = -100;
      if(_loc2_)
      {
         switch(d)
         {
            case "left":
               if(this.prevVector == "right")
               {
                  d = this.prevVector;
               }
               break;
            case "right":
               if(this.prevVector == "left")
               {
                  d = this.prevVector;
               }
               break;
            case "up":
               if(this.prevVector == "down")
               {
                  d = this.prevVector;
               }
               break;
            case "down":
               if(this.prevVector == "up")
               {
                  d = this.prevVector;
               }
               break;
            case "nothing":
               d = this.prevVector;
         }
      }
      _loc5_ = false;
      switch(d)
      {
         case "left":
            if(!_loc2_ or _loc2_ and this.prevVector != "right")
            {
               _loc4_ = this.myPaxon._x;
               _loc6_ = true;
               this.myPaxon._rotation = 180;
               this.myPaxon._x = this._parent.limitPos(this.myPaxon._x - Number(this.paxSpeed),true);
               _loc5_ = true;
            }
            break;
         case "right":
            if(!_loc2_ or _loc2_ and this.prevVector != "left")
            {
               _loc4_ = this.myPaxon._x;
               _loc6_ = true;
               this.myPaxon._rotation = 0;
               this.myPaxon._x = this._parent.limitPos(this.myPaxon._x + Number(this.paxSpeed),true);
               _loc5_ = true;
            }
            break;
         case "up":
            if(!_loc2_ or _loc2_ and this.prevVector != "down")
            {
               _loc4_ = this.myPaxon._y;
               _loc6_ = false;
               this.myPaxon._rotation = -90;
               this.myPaxon._y = this._parent.limitPos(this.myPaxon._y - Number(this.paxSpeed),false);
               _loc5_ = true;
            }
            break;
         case "down":
            if(!_loc2_ or _loc2_ and this.prevVector != "up")
            {
               _loc4_ = this.myPaxon._y;
               _loc6_ = false;
               this.myPaxon._rotation = 90;
               this.myPaxon._y = this._parent.limitPos(this.myPaxon._y + Number(this.paxSpeed),false);
               _loc5_ = true;
            }
      }
      if(this.prevVector != d)
      {
         this.myPaxon._y = this._parent.NormalizePos(this.myPaxon._y,false,this.myPaxon._rotation);
         this.myPaxon._x = this._parent.NormalizePos(this.myPaxon._x,true,this.myPaxon._rotation);
      }
      if(_loc4_ > -100)
      {
         this._parent.DrawLine(_loc4_,this.myPaxon._x,this.myPaxon._y,_loc6_);
         this.prevVector = d;
      }
   }
   function EnemyBoomTest()
   {
      var _loc2_;
      var _loc3_;
      var _loc6_;
      var _loc8_;
      var _loc7_;
      var _loc4_;
      var _loc5_;
      _loc2_ = 0;
      while(_loc2_ < this.enemysNumber - 1)
      {
         if(!this.enemys[_loc2_].isTested and this.enemys[_loc2_]._x > 0)
         {
            _loc3_ = _loc2_ + 1;
            while(_loc3_ < this.enemysNumber)
            {
               if(this.enemys[_loc3_]._x > 0)
               {
                  if(Math.sqrt(Math.pow(this.enemys[_loc3_].nX - this.enemys[_loc2_].nX,2) + Math.pow(this.enemys[_loc3_].nY - this.enemys[_loc2_].nY,2)) <= this.enemys[_loc3_].rad + this.enemys[_loc2_].rad)
                  {
                     if(this.enemys[_loc3_].speed <= this.enemys[_loc2_].speed)
                     {
                        _loc6_ = this.enemys[_loc2_].m + this.enemys[_loc3_].m;
                        _loc8_ = (2 * this.enemys[_loc3_].m * this.enemys[_loc3_].yS + (this.enemys[_loc2_].m - this.enemys[_loc3_].m) * this.enemys[_loc2_].yS) / _loc6_;
                        _loc7_ = (2 * this.enemys[_loc3_].m * this.enemys[_loc3_].xS + (this.enemys[_loc2_].m - this.enemys[_loc3_].m) * this.enemys[_loc2_].xS) / _loc6_;
                        if(this.enemys[_loc3_].Kind != "contour")
                        {
                           this.enemys[_loc3_].yS = (2 * this.enemys[_loc2_].m * this.enemys[_loc2_].yS + (this.enemys[_loc3_].m - this.enemys[_loc2_].m) * this.enemys[_loc3_].yS) / _loc6_;
                           this.enemys[_loc3_].xS = (2 * this.enemys[_loc2_].m * this.enemys[_loc2_].xS + (this.enemys[_loc3_].m - this.enemys[_loc2_].m) * this.enemys[_loc3_].xS) / _loc6_;
                           _loc5_ = this._parent.myStatistic.level * this._parent.speedK + this.enemys[_loc3_].speed;
                           _loc4_ = Math.sqrt(Math.pow(this.enemys[_loc3_].yS,2) + Math.pow(this.enemys[_loc3_].xS,2));
                           this.enemys[_loc3_].yS = _loc5_ * (this.enemys[_loc3_].yS / _loc4_);
                           this.enemys[_loc3_].xS = _loc5_ * (this.enemys[_loc3_].xS / _loc4_);
                        }
                        if(this.enemys[_loc2_].Kind != "contour")
                        {
                           this.enemys[_loc2_].yS = _loc8_;
                           this.enemys[_loc2_].xS = _loc7_;
                           _loc5_ = this._parent.myStatistic.level * this._parent.speedK + this.enemys[_loc2_].speed;
                           _loc4_ = Math.sqrt(Math.pow(this.enemys[_loc2_].yS,2) + Math.pow(this.enemys[_loc2_].xS,2));
                           this.enemys[_loc2_].yS = _loc5_ * (this.enemys[_loc2_].yS / _loc4_);
                           this.enemys[_loc2_].xS = _loc5_ * (this.enemys[_loc2_].xS / _loc4_);
                        }
                        this.enemys[_loc3_].isTested = true;
                     }
                  }
               }
               _loc3_ = _loc3_ + 1;
            }
         }
         else
         {
            this.enemys[_loc2_].isTested = false;
         }
         if(this.enemys[_loc2_].hitTest(this.myPaxon))
         {
            if(this.isGhostEater)
            {
               this._parent.myStatistic.AddScore(this.enemys[_loc2_].point);
               this._parent.PutRandom(this.enemys[_loc2_],this.enemys[_loc2_].Kind);
            }
            else
            {
               this.PaxonDie();
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      if(this.enemys[this.enemysNumber - 1].isTested)
      {
         this.enemys[this.enemysNumber - 1].isTested = false;
      }
      if(this.enemys[this.enemysNumber - 1].hitTest(this.myPaxon))
      {
         if(this.isGhostEater)
         {
            this._parent.myStatistic.AddScore(this.enemys[this.enemysNumber - 1].point);
            this._parent.PutRandom(this.enemys[this.enemysNumber - 1],this.enemys[this.enemysNumber - 1].Kind);
         }
         else
         {
            this.PaxonDie();
         }
      }
   }
   function sortEnemyX(a, b)
   {
      if(a.nX < b.nX)
      {
         return -1;
      }
      if(a.nX > b.nX)
      {
         return 1;
      }
      return 0;
   }
   function Clear()
   {
      var _loc2_;
      this.myPaxon._y = this._parent.NormalizePos(0,false,0);
      this.myPaxon._x = this._parent.NormalizePos(0,true,0);
      this.myPaxon._rotation = 0;
      _loc2_ = 0;
      while(_loc2_ < this.enemysNumber)
      {
         this.enemys[_loc2_].removeMovieClip();
         _loc2_ = _loc2_ + 1;
      }
      this.enemysNumber = 0;
      this.oldIsMive = false;
      while(this.intervalID.length > 0)
      {
         clearInterval(this.intervalID.shift());
      }
      if(this.isFast)
      {
         this.paxSpeed = int(this.paxSpeed / 2);
         this.isFast = false;
      }
      if(this.isSlow)
      {
         this.isSlow = false;
      }
      if(this.isFreez)
      {
         this.isFreez = false;
      }
      if(this.isGhostEater)
      {
         this.isGhostEater = false;
      }
   }
   function normalizeEnemyPozition()
   {
      var _loc2_;
      var _loc3_;
      do
      {
         _loc3_ = false;
         _loc2_ = 0;
         while(_loc2_ < this.enemysNumber)
         {
            if(this.enemys[_loc2_].hitTest(this.myPaxon))
            {
               this._parent.PutRandom(this.enemys[_loc2_],this.enemys[_loc2_].Kind);
               _loc3_ = true;
            }
            _loc2_ = _loc2_ + 1;
         }
      }
      while(_loc3_);
   }
   function SetPax()
   {
      this.attachMovie("Paxon","myPaxon",this.getNextHighestDepth());
      this.myPaxon._width = this.paxW;
      this.myPaxon._height = this.paxH;
      this.myPaxon._x = 0;
      this.myPaxon._y = 0;
   }
   function PaxonDie()
   {
      var _loc4_;
      this.myPaxon.attachMovie("Pacman_end","myPaxonEnd",this.getNextHighestDepth());
      _loc4_ = this.myPaxon._rotation;
      this.myPaxon.myPacman._alpha = 0;
      this.myPaxon._rotation = 0;
      this.myPaxon.myPaxonEnd._rotation = _loc4_ + 90;
      this.myPaxon.myPaxonEnd.gotoAndPlay(1);
      this.moveSound.stop();
      var _loc3_ = new Sound();
      _loc3_.attachSound("deathwav");
      if(_root.myGame.soundOn)
      {
         _loc3_.start();
      }
      this._parent.SetPause();
   }
   function PaxonDieComplete()
   {
      _root.myGame.myWorld.myLive.myPaxon.myPaxonEnd.removeMovieClip();
      _root.myGame.myWorld.myLive.myPaxon.myPacman._alpha = 100;
      _root.myGame.myWorld.DelLive();
      _root.myGame.myWorld.myLive.ReSetPaxon();
   }
   function ReSetPaxon()
   {
      this.myPaxon._y = this._parent.NormalizePos(0,false,0);
      this.myPaxon._x = this._parent.NormalizePos(0,true,0);
      this.myPaxon._rotation = 0;
      this._parent.myFild.EraseLine();
      this.normalizeEnemyPozition();
      this._parent.SetPlay();
   }
   function SetPaxSpeed(s)
   {
      this.paxSpeed = s;
   }
   function SetPaxDimension(w, h)
   {
      this.paxH = h;
      this.paxW = w;
      this.myPaxon._width = this.paxW;
      this.myPaxon._height = this.paxH;
   }
   function SetPaxCondition(c)
   {
      this.paxCondition = c;
   }
   function SetEnemy(k)
   {
      var _loc4_;
      var _loc3_;
      this.enemys[this.enemysNumber] = this.attachMovie("Enemy","myEnemy" + this.enemysNumber,this.getNextHighestDepth());
      this.enemys[this.enemysNumber].SetKind(k);
      this._parent.PutRandom(this.enemys[this.enemysNumber],k);
      this.enemysNumber++;
   }
   function SetEnemySpeed(s, m, p, k)
   {
      switch(k)
      {
         case "ordinary":
            this.eOrdinarS = s;
            this.eOrdinarM = m;
            this.eOrdinarP = p;
            break;
         case "rear":
            this.eRearS = s;
            this.eRearM = m;
            this.eRearP = p;
            break;
         case "great":
            this.eGreatS = s;
            this.eGreatM = m;
            this.eGreatP = p;
            break;
         case "contour":
            this.eContourS = s;
            this.eContourM = m;
            this.eContourP = p;
      }
      this.ReSetEnemy(k,false);
   }
   function SetEnemyDimension(w, h, k)
   {
      switch(k)
      {
         case "ordinary":
            this.eOrdinarW = w;
            this.eOrdinarH = h;
            break;
         case "rear":
            this.eRearW = w;
            this.eRearH = h;
            break;
         case "great":
            this.eGreatW = w;
            this.eGreatH = h;
            break;
         case "contour":
            this.eContourW = w;
            this.eContourH = h;
      }
      this.ReSetEnemy(k,false);
   }
   function ReSetEnemy(k, all)
   {
      var _loc2_;
      var _loc4_;
      _loc2_ = 0;
      while(_loc2_ < this.enemysNumber)
      {
         if(all)
         {
            this.enemys[_loc2_].SetKind(k);
         }
         else
         {
            _loc4_ = this.enemys[_loc2_].GetKind();
            if(_loc4_ == k)
            {
               this.enemys[_loc2_].SetKind(k);
            }
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function GetEnemys()
   {
      return this.enemys;
   }
}
