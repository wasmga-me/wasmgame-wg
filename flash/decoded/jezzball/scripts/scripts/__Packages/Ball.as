class Ball extends MovieClip
{
   var borderArray;
   var borderFactorsArray;
   var curAngle;
   var defSpeed;
   var hitTestBalls;
   var isFirst;
   var onEnterFrame;
   var startAngle;
   var startSpeed;
   var step;
   var hitLinesArray = new Array();
   var isClearing = false;
   function Ball()
   {
      super();
      var hitArea_mc = eval(this + ".ballMask_mc");
      this.hitArea = hitArea_mc;
      this.startAngle = 0.7853981633974483;
      this.curAngle = this.startAngle;
      this.defSpeed = 1;
      this.startSpeed = this.defSpeed;
      this.step = this._width * this.startSpeed;
      this.hitTestBalls = new Array();
      this.isFirst = false;
      this.borderArray = new Array(0,0,Stage.width,Stage.height);
      this.borderFactorsArray = new Array();
      this.borderFactorsArray[0] = this.borderArray[0] + this._width / 2;
      this.borderFactorsArray[1] = this.borderArray[0] + this.borderArray[2] - this._width / 2;
      this.borderFactorsArray[2] = this.borderArray[1] + this._height / 2;
      this.borderFactorsArray[3] = this.borderArray[1] + this.borderArray[3] - this._height / 2;
   }
   function setOptions(_StartAngle, _StartSpeed, _HitTestBalls, _BorderArray)
   {
      if(_StartAngle == undefined || _StartAngle == null)
      {
         this.startAngle = 0.7853981633974483;
      }
      else
      {
         this.startAngle = _StartAngle * 3.141592653589793 / 180;
         this.startAngle = this.absAngle(this.startAngle);
      }
      this.curAngle = this.startAngle;
      var _loc4_ = 10;
      var _loc5_ = -10;
      if(_StartSpeed == undefined || _StartSpeed == null)
      {
         this.startSpeed = this.defSpeed;
      }
      else if(_StartSpeed > _loc4_)
      {
         this.startSpeed = _loc4_;
      }
      else if(_StartSpeed < _loc5_)
      {
         this.startSpeed = _loc5_;
      }
      else
      {
         this.startSpeed = _StartSpeed;
      }
      this.step = this._width * this.startSpeed;
      if(_HitTestBalls != undefined && _HitTestBalls.length > 0)
      {
         this.hitTestBalls = _HitTestBalls;
      }
      if(_BorderArray != undefined && _BorderArray.length == 4 && _BorderArray[0] < _BorderArray[2] && _BorderArray[1] < _BorderArray[3])
      {
         this.borderArray = _BorderArray;
      }
      this.setPosition();
   }
   function startBall()
   {
      if(this.onEnterFrame != undefined)
      {
         return undefined;
      }
      this.onEnterFrame = function()
      {
         var _loc17_ = this._x + this.step * Math.cos(this.curAngle);
         var _loc16_ = this._y + this.step * Math.sin(this.curAngle);
         var _loc4_ = 0.5;
         var _loc18_ = -5;
         var _loc19_ = 5;
         var _loc9_ = (_loc19_ - _loc18_) * Math.random() + _loc18_;
         _loc9_ = _loc9_ * 3.141592653589793 / 180;
         if(_loc17_ < this.borderFactorsArray[0])
         {
            this.curAngle = this.mirrorAngle(this.curAngle,1.5707963267948966);
            _loc17_ = this.borderFactorsArray[0];
         }
         else if(_loc17_ > this.borderFactorsArray[1])
         {
            this.curAngle = this.mirrorAngle(this.curAngle,4.71238898038469);
            _loc17_ = this.borderFactorsArray[1];
         }
         _loc9_ = (_loc19_ - _loc18_) * Math.random() + _loc18_;
         _loc9_ = _loc9_ * 3.141592653589793 / 180;
         if(_loc16_ < this.borderFactorsArray[2])
         {
            this.curAngle = this.mirrorAngle(this.curAngle,3.141592653589793);
            _loc16_ = this.borderFactorsArray[2];
         }
         else if(_loc16_ > this.borderFactorsArray[3])
         {
            this.curAngle = this.mirrorAngle(this.curAngle,0);
            _loc16_ = this.borderFactorsArray[3];
         }
         this._x = _loc17_;
         this._y = _loc16_;
         var _loc3_ = 0;
         while(_loc3_ < this.hitLinesArray.length)
         {
            if(this.hitTest(this.hitLinesArray[_loc3_]) && this.isClearing)
            {
               this.hitLinesArray[_loc3_].removeMovieClip();
               _root.field.setLives(_root.field.getLives() - 1);
            }
            _loc3_ = _loc3_ + 1;
         }
         var _loc15_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y - this._height / 2,true);
         var _loc14_ = _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y + this._height / 2,true);
         var _loc13_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y + this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y + this._height / 2,true);
         var _loc12_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y + this._height / 2,true);
         if(_loc15_)
         {
            this.curAngle = this.mirrorAngle(this.curAngle,3.141592653589793);
            do
            {
               this._y += _loc4_;
               _loc15_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y - this._height / 2,true);
            }
            while(_loc15_);
            return undefined;
         }
         if(_loc14_)
         {
            this.curAngle = this.mirrorAngle(this.curAngle,4.71238898038469);
            do
            {
               this._x -= _loc4_;
               _loc14_ = _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y + this._height / 2,true);
            }
            while(_loc14_);
            return undefined;
         }
         if(_loc13_)
         {
            this.curAngle = this.mirrorAngle(this.curAngle,0);
            do
            {
               this._y -= _loc4_;
               _loc13_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y + this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x + this._width / 2,this._y + this._height / 2,true);
            }
            while(_loc13_);
            return undefined;
         }
         if(_loc12_)
         {
            this.curAngle = this.mirrorAngle(this.curAngle,1.5707963267948966);
            do
            {
               this._x += _loc4_;
               _loc12_ = _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y - this._height / 2,true) && _root.clearedZone_mc.hitTest(this._x - this._width / 2,this._y + this._height / 2,true);
            }
            while(_loc12_);
            return undefined;
         }
         _loc3_ = 0;
         var _loc11_;
         var _loc8_;
         var _loc10_;
         var _loc5_;
         var _loc7_;
         var _loc6_;
         while(_loc3_ < this.hitTestBalls.length)
         {
            if(this != this.hitTestBalls[_loc3_])
            {
               if(this.hitTest(this.hitTestBalls[_loc3_]))
               {
                  if(!this.hitTestBalls[_loc3_].isFirst)
                  {
                     this.isFirst = true;
                     return undefined;
                  }
                  _loc11_ = 1000000;
                  _loc8_ = Math.max(this._x,this.hitTestBalls[_loc3_]._x) - Math.min(this._x,this.hitTestBalls[_loc3_]._x);
                  _loc10_ = Math.max(this._y,this.hitTestBalls[_loc3_]._y) - Math.min(this._y,this.hitTestBalls[_loc3_]._y);
                  _loc9_ = Math.pow(_loc8_ * _loc8_ + _loc10_ * _loc10_,0.5);
                  _loc5_ = Math.acos(Math.round(_loc8_ / _loc9_ * _loc11_) / _loc11_);
                  _loc7_ = (this._width - _loc9_) * Math.cos(_loc5_);
                  _loc6_ = (this._width - _loc9_) * Math.sin(_loc5_);
                  if(this._x > this.hitTestBalls[_loc3_]._x)
                  {
                     this._x += _loc7_ / 2;
                     this.hitTestBalls[_loc3_]._x -= _loc7_ / 2;
                  }
                  else if(this._x < this.hitTestBalls[_loc3_]._x)
                  {
                     this._x -= _loc7_ / 2;
                     this.hitTestBalls[_loc3_]._x += _loc7_ / 2;
                  }
                  if(this._y > this.hitTestBalls[_loc3_]._y)
                  {
                     this._y += _loc6_ / 2;
                     this.hitTestBalls[_loc3_]._y -= _loc6_ / 2;
                  }
                  else if(this._y < this.hitTestBalls[_loc3_]._y)
                  {
                     this._y -= _loc6_ / 2;
                     this.hitTestBalls[_loc3_]._y += _loc6_ / 2;
                  }
                  while(this.hitTest(this.hitTestBalls[_loc3_]))
                  {
                     if(this._x > this.hitTestBalls[_loc3_]._x)
                     {
                        this._x += _loc4_;
                        this.hitTestBalls[_loc3_]._x -= _loc4_;
                     }
                     else if(this._x < this.hitTestBalls[_loc3_]._x)
                     {
                        this._x -= _loc4_;
                        this.hitTestBalls[_loc3_]._x += _loc4_;
                     }
                     if(this._y > this.hitTestBalls[_loc3_]._y)
                     {
                        this._y += _loc4_;
                        this.hitTestBalls[_loc3_]._y -= _loc4_;
                     }
                     else if(this._y < this.hitTestBalls[_loc3_]._y)
                     {
                        this._y -= _loc4_;
                        this.hitTestBalls[_loc3_]._y += _loc4_;
                     }
                  }
                  if(this.curAngle > this.hitTestBalls[_loc3_].curAngle)
                  {
                     _loc5_ = (this.curAngle - this.hitTestBalls[_loc3_].curAngle) / 2 + this.hitTestBalls[_loc3_].curAngle;
                  }
                  else if(this.curAngle < this.hitTestBalls[_loc3_].curAngle)
                  {
                     _loc5_ = (this.hitTestBalls[_loc3_].curAngle - this.curAngle) / 2 + this.curAngle;
                  }
                  this.curAngle = this.mirrorAngle(this.curAngle,this.absAngle(_loc5_));
                  this.hitTestBalls[_loc3_].curAngle = this.mirrorAngle(this.hitTestBalls[_loc3_].curAngle,this.absAngle(_loc5_));
                  this.hitTestBalls[_loc3_].isFirst = false;
               }
            }
            _loc3_ = _loc3_ + 1;
         }
      };
   }
   function stopBall()
   {
      delete this.onEnterFrame;
   }
   function mirrorAngle(_Angle, _DirectAngle)
   {
      var _loc2_ = this.absAngle(_Angle);
      var _loc4_ = this.absAngle(_DirectAngle);
      var _loc3_ = null;
      if(_loc4_ != _loc2_)
      {
         _loc3_ = 2 * _loc4_ - _loc2_;
         return this.absAngle(_loc3_);
      }
      return _loc2_;
   }
   function absAngle(_Angle)
   {
      if(_Angle == 0 || _Angle == 3.141592653589793)
      {
         return _Angle;
      }
      var _loc1_ = null;
      var _loc4_ = _Angle * 180 / 3.141592653589793;
      var _loc3_ = _Angle / Math.abs(_Angle);
      _loc1_ = Math.abs(_loc4_ % 360);
      if(_loc3_ == -1)
      {
         _loc1_ = 360 - _loc1_;
      }
      _loc1_ = _loc1_ * 3.141592653589793 / 180;
      return _loc1_;
   }
   function getQ(_Angle)
   {
      var _loc3_ = null;
      var _loc2_ = this.absAngle(_Angle);
      if(_loc2_ > 0 && _loc2_ < 1.5707963267948966)
      {
         _loc3_ = 1;
      }
      else if(_loc2_ > 1.5707963267948966 && _loc2_ < 3.141592653589793)
      {
         _loc3_ = 2;
      }
      else if(_loc2_ < 0 && Math.abs(_loc2_) < 1.5707963267948966)
      {
         _loc3_ = 4;
      }
      else if(_loc2_ < 0 && Math.abs(_loc2_) > 1.5707963267948966 && Math.abs(_loc2_) < 3.141592653589793)
      {
         _loc3_ = 3;
      }
      else if(Math.abs(_loc2_) == 1.5707963267948966)
      {
         _loc3_ = 0;
      }
      else if(Math.abs(_loc2_) == 0 || Math.abs(_loc2_) == 3.141592653589793)
      {
         _loc3_ = -1;
      }
      return _loc3_;
   }
   function showArrow(_Arrow, _Angle)
   {
      _Arrow._alpha = 100;
      _Arrow._xscale = _Arrow._yscale = 100;
      _Arrow._rotation = _Angle;
   }
   function setPosition()
   {
      var _loc4_ = this.borderArray[0] + this._width / 2;
      var _loc6_ = this.borderArray[0] + this.borderArray[2] - this._width / 2;
      var _loc3_ = this.borderArray[1] + this._height / 2;
      var _loc5_ = this.borderArray[1] + this.borderArray[3] - this._height / 2;
      var _loc2_;
      if(this._x < _loc4_ || this._y < _loc3_ || this._x > _loc6_ || this._y > _loc5_)
      {
         do
         {
            var isHit = false;
            this._x = Math.round((_loc6_ - _loc4_) * Math.random() + _loc4_);
            this._y = Math.round((_loc5_ - _loc3_) * Math.random() + _loc3_);
            _loc2_ = 0;
            while(_loc2_ < this.hitTestBalls.length)
            {
               if(this != this.hitTestBalls[_loc2_])
               {
                  if(this.hitTest(this.hitTestBalls[_loc2_]))
                  {
                     isHit = true;
                  }
               }
               _loc2_ = _loc2_ + 1;
            }
         }
         while(isHit);
      }
      this.borderFactorsArray = [_loc4_,_loc6_,_loc3_,_loc5_];
   }
   function setHitLinesArray(_HitLinesArray)
   {
      this.hitLinesArray = _HitLinesArray;
   }
   function setIsClearing(_isClearing)
   {
      this.isClearing = _isClearing;
   }
}
