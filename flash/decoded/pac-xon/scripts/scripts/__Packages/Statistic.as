class Statistic extends MovieClip
{
   var bonusLiveMod;
   var bonusMod;
   var bonusStep;
   var bonusSteplive;
   var fullFild;
   var level;
   var lives;
   var maxProgres;
   var progres;
   var progresNeeded;
   var progresScore;
   var realProgres;
   var score;
   var bonuses = new Array();
   function Statistic()
   {
      super();
      this.lives = 0;
      this.score = 0;
      this.progres = 0;
      this.fullFild = 0;
      this.realProgres = 0;
      this.progresNeeded = 0;
      this.progresScore = 0;
      this.maxProgres = 0;
      this.level = 1;
      this.bonusMod = 0;
      this.bonusLiveMod = 0;
   }
   function SetNewLevel(n, pn, ps)
   {
      this.level = n;
      this.maxProgres = 0;
      this.realProgres = 0;
      this.progres = 0;
      this.progresNeeded = pn;
      this.progresScore = ps;
   }
   function AddLive()
   {
      if(this.lives < 99)
      {
         this.lives++;
      }
   }
   function DelLive()
   {
      if(this.lives > 0)
      {
         this.lives--;
      }
      else
      {
         this._parent.GameOver();
      }
   }
   function AddScore(s)
   {
      var _loc2_;
      var _loc4_;
      var _loc3_;
      if(this.score < 9999999)
      {
         this.score += s;
         this.bonusMod += s;
         if(this.bonusMod >= this.bonusStep)
         {
            this.bonusMod -= this.bonusStep;
            _loc4_ = random(100);
            _loc3_ = 0;
            _loc2_ = 0;
            while(_loc2_ < this.bonuses.length)
            {
               if(this.bonuses[_loc2_].condition != "live")
               {
                  _loc3_ += this.bonuses[_loc2_].probability;
                  if(_loc4_ < _loc3_)
                  {
                     this._parent.AddBonus(this.bonuses[_loc2_].condition);
                     break;
                  }
               }
               _loc2_ = _loc2_ + 1;
            }
         }
         this.bonusLiveMod += s;
         if(this.bonusLiveMod >= this.bonusSteplive)
         {
            this.bonusLiveMod -= this.bonusSteplive;
            this._parent.AddBonus("live");
         }
      }
   }
   function BonusScore(s)
   {
      var _loc2_;
      _loc2_ = 0;
      while(_loc2_ < this.bonuses.length)
      {
         if(this.bonuses[_loc2_].condition == s)
         {
            this.AddScore(this.bonuses[_loc2_].point);
            break;
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function ResetScore()
   {
      this.score = 0;
      this.bonusMod = 0;
      this.bonusLiveMod = 0;
   }
   function AddProgres(n)
   {
      var _loc5_;
      var _loc4_;
      var _loc2_;
      if(this.realProgres < this.fullFild)
      {
         this.realProgres += n;
         this.progres = int(100 / this.fullFild * this.realProgres);
         if(this.maxProgres < this.progres)
         {
            this.AddScore((this.progres - this.maxProgres) * this.progresScore);
            _loc2_ = this.maxProgres;
            this.maxProgres = this.progres;
         }
         if(this.progres >= this.progresNeeded)
         {
            this._parent.StepLevel(this.progres);
         }
      }
   }
   function DelProgres()
   {
      if(this.realProgres > 0)
      {
         this.realProgres--;
         this.progres = int(100 / this.fullFild * this.realProgres);
      }
   }
   function AddBonusKind(dat)
   {
      this.bonuses[this.bonuses.length] = new Bonus(dat);
   }
   function SetFullFild(f)
   {
      this.fullFild = f;
   }
}
