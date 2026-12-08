class Enemy extends MovieClip
{
   var Kind;
   var isAllowGo;
   var isTested;
   var m;
   var nX;
   var nY;
   var point;
   var rad;
   var rad2;
   var speed;
   var xS;
   var yS;
   function Enemy()
   {
      super();
      this.isAllowGo = true;
      this.isTested = false;
   }
   function Heart()
   {
      if(!this._parent.isFreez)
      {
         if(this._parent.isSlow)
         {
            this.nX = this._x + this.xS / this._parent.slowFast;
            this.nY = this._y + this.yS / this._parent.slowFast;
         }
         else
         {
            this.nX = this._x + this.xS;
            this.nY = this._y + this.yS;
         }
      }
   }
   function Go()
   {
      var _loc2_;
      if(!this._parent.isFreez)
      {
         if(this.isAllowGo)
         {
            if(this._parent.isSlow)
            {
               this._x += this.xS / this._parent.slowFast;
               this._y += this.yS / this._parent.slowFast;
            }
            else
            {
               this._x += this.xS;
               this._y += this.yS;
            }
         }
         else
         {
            this._x = this.nX;
            this._y = this.nY;
            if(this._parent.isSlow)
            {
               this.nX = this._x + this.xS / this._parent.slowFast;
               this.nY = this._y + this.yS / this._parent.slowFast;
            }
            else
            {
               this.nX = this._x + this.xS;
               this.nY = this._y + this.yS;
            }
            this._parent._parent.BoomTest(this);
            this.isAllowGo = true;
         }
      }
   }
   function SetKind(k)
   {
      var _loc2_;
      this.Kind = k;
      switch(this.Kind)
      {
         case "ordinary":
            this.gotoAndStop(1);
            this._width = this._parent.eOrdinarW;
            this._height = this._parent.eOrdinarH;
            this.speed = this._parent.eOrdinarS;
            this.m = this._parent.eOrdinarM;
            this.point = this._parent.eOrdinarP;
            break;
         case "rear":
            this.gotoAndStop(2);
            this._width = this._parent.eRearW;
            this._height = this._parent.eRearH;
            this.speed = this._parent.eRearS;
            this.m = this._parent.eRearM;
            this.point = this._parent.eRearP;
            break;
         case "great":
            this.gotoAndStop(3);
            this._width = this._parent.eGreatW;
            this._height = this._parent.eGreatH;
            this.speed = this._parent.eGreatS;
            this.m = this._parent.eGreatM;
            this.point = this._parent.eGreatP;
            break;
         case "contour":
            this.gotoAndStop(4);
            this._width = this._parent.eContourW;
            this._height = this._parent.eContourH;
            this.speed = this._parent.eContourS;
            this.m = this._parent.eContourM;
            this.point = this._parent.eContourP;
      }
      this.rad2 = this._width >= this._height ? this._width : this._height;
      this.rad = int(this.rad2 / 2);
      _loc2_ = this._parent._parent.myStatistic.level * this._parent._parent.speedK + this.speed;
      if(this.Kind == "contour")
      {
         this.yS = 0;
         this.xS = _loc2_;
      }
      else
      {
         this.yS = int(_loc2_) * -0.428182669496151;
         this.xS = int(_loc2_) * -0.9036922050915067;
      }
      if(random(2) == 1)
      {
         this.yS = - this.yS;
      }
      if(random(2) == 1)
      {
         this.xS = - this.xS;
      }
   }
   function GetKind()
   {
      return this.Kind;
   }
}
