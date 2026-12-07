class Fild extends MovieClip
{
   var burned;
   var cB;
   var cPaxX;
   var cPaxY;
   var cellFilled;
   var cellHeigth;
   var cellHeigth2;
   var cellNumber;
   var cellWidth;
   var cellWidth2;
   var columns;
   var fildHeigth;
   var fildWidth;
   var lineSpeed;
   var myCell;
   var rows;
   var cellArray = new Array();
   var burnArray = new Array();
   var intervalID = new Array();
   var bonuses = new Array();
   function Fild()
   {
      super();
   }
   function BuildFild()
   {
      var _loc3_;
      var _loc2_;
      var _loc4_;
      this.fildWidth = this.cellWidth * this.columns - this.cellWidth2;
      this.fildHeigth = this.cellHeigth * this.rows - this.cellHeigth2;
      this.SetCell();
      _loc3_ = 0;
      _loc2_ = 0;
      _loc4_ = 0;
      while(_loc3_ < this.cellNumber)
      {
         if(_loc2_ == this.columns)
         {
            _loc2_ = 0;
            _loc4_ = _loc4_ + 1;
         }
         this.cellArray[_loc3_] = this.myCell.duplicateMovieClip("c_" + _loc2_ + "_" + _loc4_,this.getNextHighestDepth());
         this.cellArray[_loc3_].SetDimension(this.cellWidth,this.cellHeigth,_loc2_,_loc4_);
         this.cellArray[_loc3_].SetIon(0);
         if(_loc2_ == 0 or _loc2_ == this.columns - 1 or _loc4_ == 0 or _loc4_ == this.rows - 1)
         {
            this.cellArray[_loc3_].SetCondition("border");
         }
         else
         {
            this.cellArray[_loc3_].SetCondition("free");
         }
         _loc3_++;
         _loc2_++;
      }
      this.myCell._visible = false;
      this.burned = false;
      this.cB = 0;
   }
   function Clear()
   {
      var _loc2_;
      var _loc3_;
      _loc2_ = 0;
      while(_loc2_ < this.cellNumber)
      {
         if(this.cellArray[_loc2_].GetCondition() != "border")
         {
            this.cellArray[_loc2_].SetCondition("free");
            this.cellArray[_loc2_].SetIon(0);
            this.cellArray[_loc2_].lineDir = "";
         }
         _loc2_ = _loc2_ + 1;
      }
      while(this.intervalID.length > 0)
      {
         clearInterval(this.intervalID.shift());
      }
      _loc3_ = this.bonuses.length;
      _loc2_ = 0;
      while(_loc2_ < _loc3_)
      {
         this.bonuses[_loc2_].removeMovieClip();
         _loc2_ = _loc2_ + 1;
      }
   }
   function NormalizePos(pos, hor, rot)
   {
      var _loc2_;
      if(hor)
      {
         _loc2_ = pos % this.cellWidth;
         pos -= _loc2_ - this.cellWidth2;
      }
      else
      {
         _loc2_ = pos % this.cellHeigth;
         pos -= _loc2_ - this.cellHeigth2;
      }
      return pos;
   }
   function limitPos(pos, hor)
   {
      if(hor)
      {
         pos = pos >= this.cellWidth2 ? (pos <= this.fildWidth ? pos : this.fildWidth) : this.cellWidth2;
      }
      else
      {
         pos = pos >= this.cellHeigth2 ? (pos <= this.fildHeigth ? pos : this.fildHeigth) : this.cellHeigth2;
      }
      return pos;
   }
   function DrawLine(bPos, ePos, nPos, hor)
   {
      var _loc3_;
      var _loc5_;
      var _loc6_;
      var _loc4_;
      var _loc10_;
      var _loc8_;
      var _loc7_;
      var _loc14_;
      var _loc16_;
      var _loc9_;
      _loc9_ = false;
      if(hor)
      {
         _loc5_ = int(ePos / this.cellWidth);
         _loc6_ = int(bPos / this.cellWidth);
         if(_loc6_ != _loc5_)
         {
            _loc4_ = int(nPos / this.cellHeigth);
            _loc8_ = this["c_" + _loc5_ + "_" + _loc4_].GetCondition();
            _loc7_ = this["c_" + _loc6_ + "_" + _loc4_].GetCondition();
            switch(_loc8_)
            {
               case "line":
                  this.EraseLine();
                  this.PaxonDie();
                  break;
               case "wall":
               case "border":
                  if(_loc7_ == "free")
                  {
                     _loc9_ = true;
                  }
               default:
                  if(_loc7_ == "free")
                  {
                     if(bPos > ePos)
                     {
                        _loc10_ = _loc5_;
                        _loc5_ = _loc6_ + 1;
                        _loc6_ = _loc10_ + 1;
                     }
                     _loc3_ = _loc6_;
                     while(_loc3_ < _loc5_)
                     {
                        this["c_" + _loc3_ + "_" + _loc4_].SetCondition("line");
                        this["c_" + _loc3_ + "_" + _loc4_].lineDir = "hor";
                        _loc3_ = _loc3_ + 1;
                     }
                  }
            }
         }
      }
      else
      {
         _loc5_ = int(nPos / this.cellHeigth);
         _loc6_ = int(bPos / this.cellHeigth);
         if(_loc6_ != _loc5_)
         {
            _loc4_ = int(ePos / this.cellWidth);
            _loc8_ = this["c_" + _loc4_ + "_" + _loc5_].GetCondition();
            _loc7_ = this["c_" + _loc4_ + "_" + _loc6_].GetCondition();
            switch(_loc8_)
            {
               case "line":
                  this.EraseLine();
                  this.PaxonDie();
                  break;
               case "wall":
               case "border":
                  if(_loc7_ == "free")
                  {
                     _loc9_ = true;
                  }
               default:
                  if(_loc7_ == "free")
                  {
                     if(bPos > nPos)
                     {
                        _loc10_ = _loc5_;
                        _loc5_ = _loc6_ + 1;
                        _loc6_ = _loc10_ + 1;
                     }
                     _loc3_ = _loc6_;
                     while(_loc3_ < _loc5_)
                     {
                        this["c_" + _loc4_ + "_" + _loc3_].SetCondition("line");
                        this["c_" + _loc4_ + "_" + _loc3_].lineDir = "vert";
                        _loc3_ = _loc3_ + 1;
                     }
                  }
            }
         }
      }
      if(_loc8_ == "free" and _loc7_ != "free")
      {
         if(_root.myGame.soundOn)
         {
            this._parent.myLive.moveSound.start(0,999999);
         }
      }
      if(_loc9_)
      {
         this._parent.myLive.moveSound.stop();
         this.Fill();
      }
      else
      {
         this.cPaxX = int(ePos / this.cellWidth);
         this.cPaxY = int(nPos / this.cellHeigth);
      }
   }
   function Fill()
   {
      var _loc7_;
      var _loc6_;
      var _loc3_;
      var _loc4_;
      var _loc10_;
      var _loc5_ = new Array();
      var _loc8_ = new Array();
      var _loc9_ = new Sound();
      _loc9_.attachSound("zalivkawav");
      if(_root.myGame.soundOn)
      {
         _loc9_.start();
      }
      _loc4_ = 1;
      _loc7_ = 0;
      while(_loc7_ < this.rows)
      {
         _loc6_ = 0;
         while(_loc6_ < this.columns)
         {
            if(this["c_" + _loc6_ + "_" + _loc7_].condition == "free" and this["c_" + _loc6_ + "_" + _loc7_].ion == 0)
            {
               _loc8_[_loc4_] = true;
               this.Fill1(_loc6_,_loc7_,_loc4_);
               _loc4_ = _loc4_ + 1;
            }
            _loc6_ = _loc6_ + 1;
         }
         _loc7_ = _loc7_ + 1;
      }
      _loc6_ = 0;
      _loc7_ = 0;
      _loc5_ = this._parent.GetEnemys();
      _loc3_ = 0;
      while(_loc3_ < _loc5_.length and _loc6_ + _loc7_ < 2)
      {
         if(_loc5_.Kind != "rear")
         {
            if(_loc5_.Kind == "contour" and this["c_" + int(_loc5_[_loc3_]._x / this.cellWidth) + "_" + int(_loc5_[_loc3_]._y / this.cellHeigth)].GetCondition() != "free")
            {
               if(_loc5_.xS > 0)
               {
                  _loc4_ = this["c_" + int(_loc5_[_loc3_]._x / this.cellWidth) + "_" + int((_loc5_[_loc3_]._y + 10) / this.cellHeigth)].ion;
                  if(_loc4_ != 0)
                  {
                     _loc8_[_loc4_] = false;
                  }
                  _loc4_ = this["c_" + int(_loc5_[_loc3_]._x / this.cellWidth) + "_" + int((_loc5_[_loc3_]._y - 10) / this.cellHeigth)].ion;
                  if(_loc4_ != 0)
                  {
                     _loc8_[_loc4_] = false;
                  }
               }
               else
               {
                  _loc4_ = this["c_" + int((_loc5_[_loc3_]._x + 10) / this.cellWidth) + "_" + int(_loc5_[_loc3_]._y / this.cellHeigth)].ion;
                  if(_loc4_ != 0)
                  {
                     _loc8_[_loc4_] = false;
                  }
                  _loc4_ = this["c_" + int((_loc5_[_loc3_]._x - 10) / this.cellWidth) + "_" + int(_loc5_[_loc3_]._y / this.cellHeigth)].ion;
                  if(_loc4_ != 0)
                  {
                     _loc8_[_loc4_] = false;
                  }
               }
            }
            else
            {
               _loc4_ = this["c_" + int(_loc5_[_loc3_]._x / this.cellWidth) + "_" + int(_loc5_[_loc3_]._y / this.cellHeigth)].ion;
               if(_loc4_ != 0)
               {
                  _loc8_[_loc4_] = false;
               }
            }
         }
         _loc3_ = _loc3_ + 1;
      }
      this.cellFilled = 0;
      _loc3_ = 0;
      while(_loc3_ < this.cellNumber)
      {
         if(_loc8_[this.cellArray[_loc3_].ion])
         {
            if(this.cellArray[_loc3_].GetCondition() == "free")
            {
               this.cellArray[_loc3_].SetCondition("wall");
               this.cellFilled++;
            }
         }
         if(this.cellArray[_loc3_].GetCondition() == "line")
         {
            this.cellArray[_loc3_].SetCondition("wall");
            this.cellFilled++;
         }
         this.cellArray[_loc3_].SetIon(0);
         this.cellArray[_loc3_].lineDir = "";
         _loc3_ = _loc3_ + 1;
      }
      this._parent.AddProgres(this.cellFilled);
      this.Extinguish();
   }
   function Fill1(xZ, yZ, ion)
   {
      var _loc4_;
      var _loc10_ = new Array();
      var _loc9_ = new Array();
      var _loc12_;
      var _loc6_;
      var _loc8_;
      var _loc11_;
      var _loc7_;
      _loc4_ = 1;
      _loc10_[_loc4_] = xZ;
      _loc9_[_loc4_] = yZ;
      while(_loc4_ != 0)
      {
         xZ = _loc10_[_loc4_];
         yZ = _loc9_[_loc4_];
         _loc4_ -= 1;
         this["c_" + xZ + "_" + yZ].ion = ion;
         _loc12_ = xZ;
         while(this["c_" + xZ + "_" + yZ].condition == "free")
         {
            this["c_" + xZ + "_" + yZ].ion = ion;
            xZ = xZ + 1;
         }
         _loc6_ = xZ - 1;
         xZ = _loc12_;
         while(this["c_" + xZ + "_" + yZ].condition == "free")
         {
            this["c_" + xZ + "_" + yZ].ion = ion;
            xZ = xZ - 1;
         }
         _loc11_ = xZ + 1;
         _loc8_ = 1;
         do
         {
            yZ += _loc8_;
            xZ = _loc11_;
            while(xZ <= _loc6_)
            {
               _loc7_ = false;
               while(this["c_" + xZ + "_" + yZ].condition == "free" and this["c_" + xZ + "_" + yZ].ion != ion and xZ <= _loc6_)
               {
                  _loc7_ = true;
                  xZ = xZ + 1;
               }
               if(_loc7_)
               {
                  _loc4_ = _loc4_ + 1;
                  _loc10_[_loc4_] = xZ - 1;
                  _loc9_[_loc4_] = yZ;
               }
               do
               {
                  xZ = xZ + 1;
               }
               while((this["c_" + xZ + "_" + yZ].condition != "free" or this["c_" + xZ + "_" + yZ].ion == ion) and xZ <= _loc6_);
            }
            _loc8_ -= 3;
         }
         while(_loc8_ >= -2);
      }
   }
   function EraseLine()
   {
      var _loc2_;
      _loc2_ = 0;
      while(_loc2_ < this.cellNumber)
      {
         this.cellArray[_loc2_].EraseLine();
         this.cellArray[_loc2_].SetIon(0);
         _loc2_ = _loc2_ + 1;
      }
      this.Extinguish();
   }
   function NormalizeCountor(m)
   {
      var _loc4_;
      var _loc5_;
      var _loc2_;
      var _loc3_;
      _loc4_ = int(m._x / this.cellWidth);
      _loc5_ = int(m._y / this.cellHeigth);
      _loc3_ = 0;
      loop0:
      while(true)
      {
         _loc2_ = _loc4_ - _loc3_;
         while(_loc2_ <= _loc4_ + _loc3_)
         {
            if(this["c_" + _loc2_ + "_" + (_loc5_ + _loc3_)].GetCondition() != "free")
            {
               break loop0;
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc2_ = _loc4_ - _loc3_;
         while(_loc2_ <= _loc4_ + _loc3_)
         {
            if(this["c_" + _loc2_ + "_" + (_loc5_ - _loc3_)].GetCondition() != "free")
            {
               m._x = _loc2_ <= _loc4_ ? _loc2_ * this.cellWidth + this.cellWidth : _loc2_ * this.cellWidth;
               m._y = (_loc5_ - _loc3_) * this.cellHeigth + this.cellHeigth;
               return undefined;
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc2_ = _loc5_ - _loc3_ + 1;
         while(_loc2_ < _loc5_ + _loc3_)
         {
            if(this["c_" + (_loc4_ + _loc3_) + "_" + _loc2_].GetCondition() != "free")
            {
               m._x = (_loc4_ + _loc3_) * this.cellWidth;
               m._y = _loc2_ <= _loc5_ ? _loc2_ * this.cellHeigth + this.cellHeigth : _loc2_ * this.cellHeigth;
               return undefined;
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc2_ = _loc5_ - _loc3_ + 1;
         while(_loc2_ < _loc5_ + _loc3_)
         {
            if(this["c_" + (_loc4_ - _loc3_) + "_" + _loc2_].GetCondition() != "free")
            {
               m._x = (_loc4_ - _loc3_) * this.cellWidth + this.cellWidth;
               m._y = _loc2_ <= _loc5_ ? _loc2_ * this.cellHeigth + this.cellHeigth : _loc2_ * this.cellHeigth;
               return undefined;
            }
            _loc2_ = _loc2_ + 1;
         }
         if(_loc3_ >= 16)
         {
            return undefined;
         }
         _loc3_ = _loc3_ + 1;
      }
      m._x = _loc2_ <= _loc4_ ? _loc2_ * this.cellWidth + this.cellWidth : _loc2_ * this.cellWidth;
      m._y = (_loc5_ + _loc3_) * this.cellHeigth;
      return undefined;
   }
   function PutRandom(m, w)
   {
      var _loc2_;
      var _loc3_;
      var _loc4_;
      switch(w)
      {
         case "contour":
            do
            {
               _loc2_ = random(this.columns);
               _loc3_ = random(this.rows);
            }
            while(this["c_" + _loc2_ + "_" + _loc3_].GetCondition() != "free");
            m._x = _loc2_ * this.cellWidth + this.cellWidth2;
            m._y = _loc3_ * this.cellHeigth + this.cellHeigth2;
            this.NormalizeCountor(m);
            break;
         case "great":
         case "ordinary":
            do
            {
               _loc2_ = random(this.columns);
               _loc3_ = random(this.rows);
            }
            while(this["c_" + _loc2_ + "_" + _loc3_].GetCondition() != "free");
            m._x = _loc2_ * this.cellWidth + this.cellWidth2;
            m._y = _loc3_ * this.cellHeigth + this.cellHeigth2;
            break;
         case "rear":
            _loc4_ = 0;
            do
            {
               _loc4_ = _loc4_ + 1;
               _loc2_ = random(this.columns);
               _loc3_ = random(this.rows);
            }
            while(this["c_" + _loc2_ + "_" + _loc3_].GetCondition() != "wall" and _loc4_ < 15);
            if(_loc4_ < 15)
            {
               m._x = _loc2_ * this.cellWidth + this.cellWidth2;
               m._y = _loc3_ * this.cellHeigth + this.cellHeigth2;
            }
            else
            {
               m._x = -100;
               m._y = -100;
               this.intervalID[this.intervalID.length] = setInterval(this,"PutReareAgain",5000,m,this.intervalID.length);
            }
         default:
            return;
      }
   }
   function PutReareAgain(m, iID)
   {
      var _loc2_;
      var _loc3_;
      var _loc4_;
      if(!this._parent.isPaused)
      {
         _loc2_ = 0;
         do
         {
            _loc2_ = _loc2_ + 1;
            _loc3_ = random(this.columns);
            _loc4_ = random(this.rows);
         }
         while(this["c_" + _loc3_ + "_" + _loc4_].GetCondition() != "wall" and _loc2_ < 15);
         if(_loc2_ < 15)
         {
            m._x = _loc3_ * this.cellWidth + this.cellWidth2;
            m._y = _loc4_ * this.cellHeigth + this.cellHeigth2;
            clearInterval(this.intervalID[iID]);
         }
      }
   }
   function BoomBonuses(e)
   {
      var _loc2_;
      var _loc3_;
      _loc3_ = this.bonuses.length;
      _loc2_ = 0;
      while(_loc2_ < _loc3_)
      {
         if(e.hitTest(this.bonuses[_loc2_]))
         {
            this.bonuses[_loc2_]._x = -100;
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function PaxonBonuses(e)
   {
      var _loc2_;
      var _loc3_;
      _loc3_ = this.bonuses.length;
      _loc2_ = 0;
      while(_loc2_ < _loc3_)
      {
         if(e.hitTest(this.bonuses[_loc2_]))
         {
            this.bonuses[_loc2_]._x = -100;
            return this.bonuses[_loc2_].condtion;
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function RotateContour(e)
   {
      var _loc3_;
      var _loc4_;
      if(Math.abs(e.yS) > 0)
      {
         _loc4_ = int(e.nY / this.cellHeigth);
         if(this["c_" + int((e.nX + 5) / this.cellWidth) + "_" + _loc4_].condition != "free" and this["c_" + int((e.nX - 5) / this.cellWidth) + "_" + _loc4_].condition != "free")
         {
            e.xS = Math.abs(e.yS);
            if(this["c_" + int((e._x - 5) / this.cellWidth) + "_" + int(e._y / this.cellHeigth)].condition == "free")
            {
               e.xS = - e.xS;
            }
            e.yS = 0;
            e.nX = int(e._x / this.cellWidth) * this.cellWidth;
            e.isAllowGo = false;
         }
         else if(this["c_" + int((e.nX + 5) / this.cellWidth) + "_" + _loc4_].condition == "free" and this["c_" + int((e.nX - 5) / this.cellWidth) + "_" + _loc4_].condition == "free")
         {
            e.xS = Math.abs(e.yS);
            if(this["c_" + int((e._x - 5) / this.cellWidth) + "_" + int(e._y / this.cellHeigth)].condition != "free")
            {
               e.xS = - e.xS;
            }
            e.yS = 0;
            e.nX = int(e._x / this.cellWidth) * this.cellWidth;
            e.isAllowGo = false;
         }
      }
      else
      {
         _loc3_ = int(e.nX / this.cellWidth);
         if(this["c_" + _loc3_ + "_" + int((e.nY + 5) / this.cellHeigth)].condition != "free" and this["c_" + _loc3_ + "_" + int((e.nY - 5) / this.cellHeigth)].condition != "free")
         {
            e.yS = Math.abs(e.xS);
            if(this["c_" + int(e._x / this.cellWidth) + "_" + int((e._y - 5) / this.cellHeigth)].condition == "free")
            {
               e.yS = - e.yS;
            }
            e.xS = 0;
            e.nY = int(e._y / this.cellHeigth) * this.cellHeigth;
            e.isAllowGo = false;
         }
         else if(this["c_" + _loc3_ + "_" + int((e.nY + 5) / this.cellHeigth)].condition == "free" and this["c_" + _loc3_ + "_" + int((e.nY - 5) / this.cellHeigth)].condition == "free")
         {
            e.yS = Math.abs(e.xS);
            if(this["c_" + int(e._x / this.cellWidth) + "_" + int((e._y - 5) / this.cellHeigth)].condition != "free")
            {
               e.yS = - e.yS;
            }
            e.xS = 0;
            e.nY = int(e._y / this.cellHeigth) * this.cellHeigth;
            e.isAllowGo = false;
         }
      }
   }
   function BoomTest(e)
   {
      var _loc7_;
      var _loc8_;
      var _loc5_;
      var _loc4_;
      var _loc6_;
      var _loc3_;
      this.BoomBonuses(e);
      if(e.Kind == "contour")
      {
         this.RotateContour(e);
      }
      else
      {
         _loc5_ = int(e.nX / this.cellWidth);
         _loc4_ = int(e.nY / this.cellHeigth);
         _loc6_ = true;
         _loc3_ = 0;
         _loc3_ = this.CheckBoom(_loc5_,_loc4_,e);
         if(_loc3_ > 0)
         {
            e.yS = - e.yS;
            e.xS = - e.xS;
            e.nX = e._x + e.xS;
            e.nY = e._y + e.yS;
         }
         else
         {
            _loc3_ = this.CheckBoom(_loc5_ - 1,_loc4_,e);
            if(_loc3_ > 0)
            {
               e.nX += _loc3_ * 2;
               e.nY = e._y + e.yS;
               e.xS = - e.xS;
            }
            else
            {
               _loc3_ = this.CheckBoom(_loc5_ + 1,_loc4_,e);
               if(_loc3_ > 0)
               {
                  e.nX -= _loc3_ * 2;
                  e.nY = e._y + e.yS;
                  e.xS = - e.xS;
                  _loc6_ = false;
               }
               else
               {
                  _loc3_ = this.CheckBoom(_loc5_,_loc4_ - 1,e);
                  if(_loc3_ > 0)
                  {
                     e.nY += _loc3_ * 2;
                     e.nX = e._x + e.xS;
                     e.yS = - e.yS;
                  }
                  else
                  {
                     _loc3_ = this.CheckBoom(_loc5_,_loc4_ + 1,e);
                     if(_loc3_ > 0)
                     {
                        e.nY -= _loc3_ * 2;
                        e.nX = e._x + e.xS;
                        e.yS = - e.yS;
                     }
                     else
                     {
                        _loc3_ = this.CheckBoom(_loc5_ - 1,_loc4_ - 1,e);
                        if(_loc3_ > 0)
                        {
                           e.yS = - e.yS;
                           e.xS = - e.xS;
                        }
                        else
                        {
                           _loc3_ = this.CheckBoom(_loc5_ - 1,_loc4_ + 1,e);
                           if(_loc3_ > 0)
                           {
                              e.yS = - e.yS;
                              e.xS = - e.xS;
                           }
                           else
                           {
                              _loc3_ = this.CheckBoom(_loc5_ + 1,_loc4_ + 1,e);
                              if(_loc3_ > 0)
                              {
                                 e.yS = - e.yS;
                                 e.xS = - e.xS;
                              }
                              else
                              {
                                 _loc3_ = this.CheckBoom(_loc5_ + 1,_loc4_ + 1,e);
                                 if(_loc3_ > 0)
                                 {
                                    e.yS = - e.yS;
                                    e.xS = - e.xS;
                                 }
                              }
                           }
                        }
                     }
                  }
               }
            }
         }
      }
      if(!_loc6_)
      {
         e.isAllowGo = false;
      }
   }
   function CheckBoom(c, r, e)
   {
      var _loc2_;
      _loc2_ = this.FastCRIntersectionCheckingDif(c,r,e);
      if(_loc2_ > 0)
      {
         this["c_" + c + "_" + r].SetCondition("lineBurn");
         if(e.Kind == "great")
         {
            this["c_" + c + "_" + r].BigBoom();
         }
         e.isAllowGo = false;
      }
      return _loc2_;
   }
   function FastCRIntersectionCheckingDif(ccX, ccY, C)
   {
      var _loc6_;
      var _loc4_;
      var _loc5_;
      var _loc2_;
      var _loc7_;
      while(true)
      {
         if(ccX < 0)
         {
            _loc6_ = 0;
            _loc4_ = - this.cellWidth;
            _loc5_ = this["c_0_" + ccY].maxY;
            _loc2_ = this["c_0_" + ccY].minY;
            break;
         }
         if(ccX > this.columns - 1)
         {
            _loc4_ = this.columns * this.cellWidth;
            _loc6_ = _loc4_ + this.cellWidth;
            _loc5_ = this["c_0_" + ccY].maxY;
            _loc2_ = this["c_0_" + ccY].minY;
            break;
         }
         if(ccY < 0)
         {
            _loc6_ = this["c_" + ccX + "_" + 0].maxX;
            _loc4_ = this["c_" + ccX + "_" + 0].minX;
            _loc5_ = 0;
            _loc2_ = - this.cellHeigth;
            break;
         }
         if(ccY > this.rows - 1)
         {
            _loc6_ = this["c_" + ccX + "_" + 0].maxX;
            _loc4_ = this["c_" + ccX + "_" + 0].minX;
            _loc2_ = this.cellHeigth * this.rows;
            _loc5_ = _loc2_ + this.cellHeigth;
            break;
         }
         _loc7_ = this["c_" + ccX + "_" + ccY];
         switch(C.GetKind())
         {
            case "contour":
            case "great":
            case "ordinary":
               if(_loc7_.condition == "free")
               {
                  return 0;
               }
               break;
            case "rear":
               if(_loc7_.condition == "wall" or _loc7_.condition == "border")
               {
                  return 0;
               }
         }
         _loc6_ = _loc7_.maxX;
         _loc4_ = _loc7_.minX;
         _loc5_ = _loc7_.maxY;
         _loc2_ = _loc7_.minY;
         break;
      }
      _loc6_ -= C.nX;
      _loc5_ -= C.nY;
      _loc4_ -= C.nX;
      _loc2_ -= C.nY;
      if(_loc6_ < 0)
      {
         if(_loc5_ < 0)
         {
            return C.rad2 - (_loc6_ * _loc6_ + _loc5_ * _loc5_);
         }
         if(_loc2_ > 0)
         {
            return C.rad2 - (_loc6_ * _loc6_ + _loc2_ * _loc2_);
         }
         return C.rad - Math.abs(_loc6_);
      }
      if(_loc4_ > 0)
      {
         if(_loc5_ < 0)
         {
            return C.rad2 - _loc4_ * _loc4_;
         }
         if(_loc2_ > 0)
         {
            return C.rad2 - (_loc4_ * _loc4_ + _loc2_ + _loc2_);
         }
         return C.rad - _loc4_;
      }
      if(_loc5_ < 0)
      {
         return C.rad - Math.abs(_loc5_);
      }
      if(_loc2_ > 0)
      {
         return C.rad - _loc2_;
      }
      return C.rad;
   }
   function Extinguish()
   {
      while(this.burnArray.length > 0)
      {
         this.burnArray.shift();
      }
      this.burned = false;
      this.cB = 0;
   }
   function BurnNext(xB, yB)
   {
      if(this["c_" + xB + "_" + yB].lineDir == "hor")
      {
         if(xB - 1 == this.cPaxX and yB == this.cPaxY or xB + 1 == this.cPaxX and yB == this.cPaxY)
         {
            this.PaxonDie();
            return false;
         }
         if(this["c_" + (xB - 1) + "_" + yB].condition == "line")
         {
            this["c_" + (xB - 1) + "_" + yB].SetCondition("Burn");
            this.burnArray.push(new CellVector(xB - 1,yB));
         }
         if(this["c_" + (xB + 1) + "_" + yB].condition == "line")
         {
            this["c_" + (xB + 1) + "_" + yB].SetCondition("Burn");
            this.burnArray.push(new CellVector(xB + 1,yB));
         }
      }
      else
      {
         if(xB == this.cPaxX and yB - 1 == this.cPaxY or xB == this.cPaxX and yB + 1 == this.cPaxY)
         {
            this.PaxonDie();
            return false;
         }
         if(this["c_" + xB + "_" + (yB - 1)].condition == "line")
         {
            this["c_" + xB + "_" + (yB - 1)].SetCondition("Burn");
            this.burnArray.push(new CellVector(xB,yB - 1));
         }
         if(this["c_" + xB + "_" + (yB + 1)].condition == "line")
         {
            this["c_" + xB + "_" + (yB + 1)].SetCondition("Burn");
            this.burnArray.push(new CellVector(xB,yB + 1));
         }
      }
      return true;
   }
   function Fire()
   {
      this.cB += this.lineSpeed;
      var _loc4_;
      var _loc3_;
      var _loc2_;
      if(this.cB > this.cellWidth)
      {
         if(this.lineSpeed < this.cellWidth)
         {
            this.cB %= this.cellWidth;
            _loc4_ = this.burnArray.length;
            _loc3_ = 0;
            do
            {
               _loc3_ = _loc3_ + 1;
               _loc2_ = this.burnArray.shift();
            }
            while(this.BurnNext(_loc2_.cX,_loc2_.cY) and _loc3_ <= _loc4_);
         }
      }
   }
   function Heart()
   {
      if(this.burned)
      {
         this.Fire();
      }
   }
   function AddBonus(c)
   {
      var _loc3_;
      var _loc4_;
      _loc3_ = this.bonuses.length;
      _loc4_ = false;
      var _loc5_;
      switch(c)
      {
         case "freez":
            this.bonuses[_loc3_] = this.attachMovie("freez","bonus" + _loc3_,this.getNextHighestDepth());
            _loc4_ = true;
            this.bonuses[_loc3_].condtion = "freez";
            break;
         case "ghostEater":
            this.bonuses[_loc3_] = this.attachMovie("ghostEater","bonus" + _loc3_,this.getNextHighestDepth());
            _loc4_ = true;
            this.bonuses[_loc3_].condtion = "ghostEater";
            break;
         case "live":
            this._parent.attachMovie("ExtraLife","MyExtraLife",this.getNextHighestDepth());
            this._parent.MyExtraLife._x = 220;
            this._parent.MyExtraLife._y = 174;
            _loc5_ = new Sound();
            _loc5_.attachSound("add_lifewav");
            this.intervalID[this.intervalID.length] = setInterval(this,"AddLiveComplete",500,this.intervalID.length);
            if(_root.myGame.soundOn)
            {
               _loc5_.start();
            }
            this._parent.AddLive();
            break;
         case "slow":
            this.bonuses[_loc3_] = this.attachMovie("slow","bonus" + _loc3_,this.getNextHighestDepth());
            this.bonuses[_loc3_].condtion = "slow";
            _loc4_ = true;
            break;
         case "fast":
            this.bonuses[_loc3_] = this.attachMovie("fast","bonus" + _loc3_,this.getNextHighestDepth());
            this.bonuses[_loc3_].condtion = "fast";
            _loc4_ = true;
      }
      if(_loc4_)
      {
         this.bonuses[_loc3_]._x = this.cellWidth + random(this.cellWidth * (this.columns - 2));
         this.bonuses[_loc3_]._y = this.cellHeigth + random(this.cellHeigth * (this.rows - 2));
      }
   }
   function AddLiveComplete(iID)
   {
      this._parent.MyExtraLife.removeMovieClip();
      clearInterval(this.intervalID[iID]);
   }
   function PaxonDie()
   {
      this._parent.myLive.PaxonDie();
   }
   function SetCell()
   {
      this.attachMovie("Cell","myCell",this.getNextHighestDepth());
      this.myCell._width = this.cellWidth;
      this.myCell._height = this.cellHeigth;
   }
   function SetCellDimension(w, h)
   {
      this.cellWidth = int(w);
      this.cellHeigth = int(h);
      this.cellWidth2 = this.cellWidth / 2;
      this.cellHeigth2 = this.cellHeigth / 2;
   }
   function SetFildDimension(w, h)
   {
      this.columns = int(w);
      this.rows = int(h);
      this.cellNumber = this.columns * this.rows;
      this._parent.SetFullFild(this.cellNumber - this.columns * 2 - this.rows * 2 + 4);
   }
   function GetCellNumbers()
   {
      return this.cellNumber;
   }
   function GetCellCondition(c, r)
   {
      return this["c_" + int(c / this.cellWidth) + "_" + int(r / this.cellHeigth)].GetCondition();
   }
}
