class Cell extends MovieClip
{
   var condition;
   var ion;
   var lineDir;
   var maxX;
   var maxY;
   var minX;
   var minY;
   function Cell()
   {
      super();
   }
   function EraseLine()
   {
      if(this.condition == "line" or this.condition == "lineBurn")
      {
         this.SetCondition("free");
      }
   }
   function IsValid(i)
   {
      if(this.condition == "free" and this.ion == 0)
      {
         this.ion = i;
         return true;
      }
      return false;
   }
   function SetDimension(w, h, c, r)
   {
      this._width = w;
      this._height = h;
      this._x = w * c;
      this._y = h * r;
      this.minX = this._x;
      this.maxX = this.minX + this._width;
      this.minY = this._y;
      this.maxY = this.minY + this._height;
   }
   function SetCondition(c)
   {
      var _loc4_;
      switch(c)
      {
         case "free":
            this.condition = c;
            this.lineDir = "";
            this.gotoAndStop(1);
            break;
         case "wall":
            this.condition = c;
            this.lineDir = "";
            this.gotoAndStop(2);
            break;
         case "border":
            this.condition = c;
            this.gotoAndStop(3);
            break;
         case "line":
            this.condition = "line";
            this.gotoAndStop(4);
            break;
         case "lineBurn":
            if(!this._parent._parent.myLive.isGhostEater)
            {
               if(this.condition == "line")
               {
                  _loc4_ = new Sound();
                  _loc4_.attachSound("udar_wraga");
                  if(_root.myGame.soundOn)
                  {
                     _loc4_.start();
                  }
                  this.condition = "lineBurn";
                  this._parent.burnArray.push(new CellVector(int(this._x / this._width),int(this._y / this._height)));
                  this._parent.burned = true;
                  this.gotoAndStop(5); //unpopped
               }
            }
            break;
         case "Burn":
            this.condition = "lineBurn";
            this.gotoAndStop(5);
         default:
            return;
      }
   }
   function BigBoom()
   {
      if(!this._parent._parent.myLive.isGhostEater)
      {
         if(this.condition == "wall")
         {
            this.condition = "free";
            this.lineDir = "";
            this.gotoAndStop(1);
            this._parent._parent.DelProgres();
         }
      }
   }
   function SetIon(i)
   {
      this.ion = i;
   }
   function GetCondition()
   {
      if(this.condition == "lineBurn")
      {
         return "line";
      }
      return this.condition;
   }
   function GetIon()
   {
      return this.ion;
   }
}
