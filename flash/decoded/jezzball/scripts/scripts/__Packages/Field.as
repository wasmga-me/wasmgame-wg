class Field
{
   var _xmouse;
   var _ymouse;
   var bottomPlace;
   var clearedZone_mc;
   var counter;
   var curPos;
   var fieldObject;
   var isFirstChanged;
   var leftPlace;
   var mouse_mc;
   var onEnterFrame;
   var place;
   var pos;
   var retObject;
   var rightPlace;
   var topPlace;
   var fps = 25;
   var field_mc = null;
   var fieldMask_mc = null;
   var XSteps = null;
   var YSteps = null;
   var Xstep = null;
   var Ystep = null;
   var x = null;
   var y = null;
   var alpha = null;
   var clearingSpeed = null;
   var isClearing = false;
   var ballsArray = new Array();
   var level = 1;
   var points = 0;
   var numbOfBallsInLevel = 0;
   var cleared = 0;
   var clearedPlaces = 0;
   var lives = 0;
   var time = 0;
   var isPause = false;
   var gameOver = false;
   function Field()
   {
      this.numbOfBallsInLevel = this.level + 1;
      this.lives = this.numbOfBallsInLevel;
      this.time = 1500 + this.level * 250;
      Mouse.hide();
      _root.attachMovie("mouse","mouse_mc",_root.getNextHighestDepth());
      _root.mouse_mc._x = _root._xmouse;
      _root.mouse_mc._y = _root._ymouse;
      _root.mouse_mc.pos = 1;
      _root.mouse_mc.fieldObject = this;
      _root.onMouseWheel = function()
      {
         if(!this.mouse_mc._visible)
         {
            return;
         }
         if(this.mouse_mc.pos == 1)
         {
            this.mouse_mc._rotation = -90;
            this.mouse_mc.pos = 2;
         }
         else
         {
            this.mouse_mc._rotation = 0;
            this.mouse_mc.pos = 1;
         }
         updateAfterEvent();
      };
      _root.onMouseMove = function()
      {
         var _loc5_ = this.clearedZone_mc._xmouse >= 0;
         var _loc4_ = this.clearedZone_mc._xmouse <= this.clearedZone_mc._width;
         var _loc3_ = this.clearedZone_mc._ymouse >= 0;
         var _loc2_ = this.clearedZone_mc._ymouse <= this.clearedZone_mc._height;
         if(_loc5_ && _loc4_ && _loc3_ && _loc2_)
         {
            Mouse.hide();
            this.mouse_mc._visible = true;
            this.mouse_mc._x = this._xmouse;
            this.mouse_mc._y = this._ymouse;
         }
         else
         {
            Mouse.show();
            this.mouse_mc._visible = false;
         }
         updateAfterEvent();
      };
      Mouse.addListener(_root);
   }
   function createField(_XSteps, _YSteps, _Xstep, _Ystep, _Xcoord, _Ycoord, _AlphaField, _ClearingSpeed)
   {
      if(this.field_mc != undefined)
      {
         this.field_mc.removeMovieClip();
      }
      this.XSteps = _XSteps;
      this.YSteps = _YSteps;
      this.Xstep = _Xstep;
      this.Ystep = _Ystep;
      this.x = _Xcoord;
      this.y = _Ycoord;
      this.alpha = _AlphaField;
      this.clearingSpeed = _ClearingSpeed;
      var placeName = "";
      var place_mc = null;
      this.field_mc = _root.createEmptyMovieClip("field_mc",_root.getNextHighestDepth());
      this.field_mc.swapDepths(_root.mouse_mc.getDepth());
      this.field_mc._x = this.x;
      this.field_mc._y = this.y;
      var i = 1;
      while(i <= this.YSteps)
      {
         var j = 1;
         while(j <= this.XSteps)
         {
            placeName = "place_X" + j + "Y" + i;
            this.field_mc.attachMovie("place",placeName,this.field_mc.getNextHighestDepth());
            placeName = this.field_mc + "." + placeName;
            place_mc = eval(placeName);
            place_mc._height = this.Ystep;
            place_mc._width = this.Xstep;
            place_mc._x = this.Xstep * (j - 1);
            place_mc._y = this.Ystep * (this.YSteps - i);
            place_mc._alpha = this.alpha;
            place_mc.X = j;
            place_mc.Y = i;
            place_mc.fieldObject = this;
            place_mc.isCleared = false;
            place_mc.onPress = function()
            {
               this.fieldObject.clearing(this,_root.mouse_mc);
            };
            j++;
         }
         i++;
      }
      this.fieldMask_mc = _root.createEmptyMovieClip("fieldMask_mc",_root.getNextHighestDepth());
      _root.clearedZone_mc.setMask(this.fieldMask_mc);
      this.fieldMask_mc._x = this.field_mc._x;
      this.fieldMask_mc._y = this.field_mc._y;
   }
   function zeroField()
   {
      var placeName = "";
      var place_mc = null;
      var i = 1;
      while(i <= this.YSteps)
      {
         var j = 1;
         while(j <= this.XSteps)
         {
            placeName = "place_X" + j + "Y" + i;
            placeName = _root.field_mc + "." + placeName;
            place_mc = eval(placeName);
            place_mc.gotoAndStop(1);
            delete place_mc.pos;
            j++;
         }
         i++;
      }
   }
   function addBalls()
   {
      _root.balls_mc.removeMovieClip();
      this.ballsArray = new Array();
      _root.createEmptyMovieClip("balls_mc",_root.getNextHighestDepth());
      _root.balls_mc.swapDepths(_root.mouse_mc.getDepth());
      _root.balls_mc.swapDepths(_root.change_mc.getDepth());
      if(_root.clearedZone_mc.oldDepth == undefined)
      {
         _root.clearedZone_mc.oldDepth = _root.clearedZone_mc.getDepth();
      }
      var _loc9_ = [45,60,30,135,120,150];
      var _loc7_ = [-1,1];
      var _loc10_ = 0.44;
      var _loc6_ = null;
      var _loc8_ = null;
      var _loc11_ = [19,40,512,320];
      var _loc12_ = null;
      var _loc4_ = null;
      var _loc5_ = 0;
      var _loc3_ = 0;
      while(_loc3_ < this.numbOfBallsInLevel)
      {
         _loc4_ = _root.balls_mc.attachMovie("ball","ball" + _loc5_ + "_mc",_root.balls_mc.getNextHighestDepth());
         this.ballsArray.push(_loc4_);
         _loc4_._x = _loc4_._y = -100;
         _loc5_ = _loc5_ + 1;
         _loc3_ = _loc3_ + 1;
      }
      _loc3_ = 0;
      while(_loc3_ < this.ballsArray.length)
      {
         _loc6_ = _loc9_[Math.round((_loc9_.length - 1) * Math.random())];
         _loc8_ = _loc7_[Math.round((_loc7_.length - 1) * Math.random())];
         this.ballsArray[_loc3_].setOptions(_loc6_ * _loc8_,_loc10_,this.ballsArray,_loc11_);
         _loc3_ = _loc3_ + 1;
      }
   }
   function removeBalls()
   {
      _root.balls_mc.removeMovieClip();
   }
   function startBalls()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.ballsArray.length)
      {
         this.ballsArray[_loc2_].startBall();
         _loc2_ = _loc2_ + 1;
      }
   }
   function stopBalls()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.ballsArray.length)
      {
         this.ballsArray[_loc2_].stopBall();
         _loc2_ = _loc2_ + 1;
      }
   }
   function clearing(place_mc, mouse_mc)
   {
      if(place_mc._currentframe != 1 || this.isClearing)
      {
         return undefined;
      }
      this.isClearing = true;
      mouse_mc.place = place_mc;
      mouse_mc.drawRect = this.drawRect;
      mouse_mc.checkField = this.checkField;
      mouse_mc.stopBalls = this.stopBalls;
      mouse_mc.startBalls = this.startBalls;
      mouse_mc.isInArray = this.isInArray;
      mouse_mc.XSteps = this.XSteps;
      mouse_mc.YSteps = this.YSteps;
      mouse_mc.Xstep = this.Xstep;
      mouse_mc.Ystep = this.Ystep;
      mouse_mc.fieldMask_mc = this.fieldMask_mc;
      mouse_mc.topPlace = eval(place_mc._parent + ".place_X" + place_mc.X + "Y" + (place_mc.Y + 1));
      mouse_mc.bottomPlace = eval(place_mc._parent + ".place_X" + place_mc.X + "Y" + (place_mc.Y - 1));
      mouse_mc.leftPlace = eval(place_mc._parent + ".place_X" + (place_mc.X - 1) + "Y" + place_mc.Y);
      mouse_mc.rightPlace = eval(place_mc._parent + ".place_X" + (place_mc.X + 1) + "Y" + place_mc.Y);
      mouse_mc.clearingSpeed = this.clearingSpeed;
      mouse_mc.counter = 0;
      mouse_mc.ballsArray = this.ballsArray;
      mouse_mc.isFirstChanged = false;
      delete mouse_mc.onEnterFrame;
      mouse_mc.onEnterFrame = function()
      {
         if(_root.field.getPause())
         {
            return undefined;
         }
         if(this.place._currentframe == 1 && !this.isFirstChanged)
         {
            this.isFirstChanged = true;
            var hitLinesArray = new Array();
            this.place.gotoAndStop(2);
            this.retObject = new Object();
            this.retObject.retTopArray = new Array();
            this.retObject.retBottomArray = new Array(this.place);
            this.retObject.pos = this.pos;
            this.curPos = this.pos;
            this.fieldMask_mc.first_mc.removeMovieClip();
            this.fieldMask_mc.second_mc.removeMovieClip();
            this.fieldMask_mc.attachMovie("hitPlace","first_mc",this.fieldMask_mc.getNextHighestDepth());
            hitLinesArray.push(this.fieldMask_mc.first_mc);
            this.fieldMask_mc.first_mc._alpha = 0;
            if(this.curPos == 1)
            {
               this.fieldMask_mc.first_mc._x = this.place._x;
               this.fieldMask_mc.first_mc._width = this.place._width;
               this.fieldMask_mc.first_mc._y = this.place._y;
               this.fieldMask_mc.first_mc._height = 0;
            }
            else if(this.curPos == 2)
            {
               this.fieldMask_mc.first_mc._x = this.place._x;
               this.fieldMask_mc.first_mc._width = 0;
               this.fieldMask_mc.first_mc._y = this.place._y;
               this.fieldMask_mc.first_mc._height = this.place._height;
            }
            this.fieldMask_mc.attachMovie("hitPlace","second_mc",this.fieldMask_mc.getNextHighestDepth());
            hitLinesArray.push(this.fieldMask_mc.second_mc);
            this.fieldMask_mc.second_mc._alpha = 0;
            this.fieldMask_mc.second_mc._x = this.place._x;
            this.fieldMask_mc.second_mc._width = this.place._width;
            this.fieldMask_mc.second_mc._y = this.place._y;
            this.fieldMask_mc.second_mc._height = this.place._height;
            var i = 0;
            while(i < this.ballsArray.length)
            {
               this.ballsArray[i].setHitLinesArray(hitLinesArray);
               this.ballsArray[i].setIsClearing(true);
               i++;
            }
            return undefined;
         }
         this.counter++;
         if(this.counter < this.clearingSpeed)
         {
            return undefined;
         }
         this.counter = 0;
         var error1 = false;
         var error2 = false;
         switch(this.curPos)
         {
            case 1:
               if(this.topPlace != undefined && this.topPlace._currentframe == 1 && this.fieldMask_mc.first_mc != undefined)
               {
                  this.topPlace.gotoAndStop(3);
                  this.retObject.retTopArray.push(this.topPlace);
                  this.fieldMask_mc.first_mc._y = this.topPlace._y;
                  this.fieldMask_mc.first_mc._height += this.topPlace._height;
                  this.topPlace = eval(this.topPlace._parent + ".place_X" + this.topPlace.X + "Y" + (this.topPlace.Y + 1));
               }
               else if(this.topPlace != undefined && this.fieldMask_mc.first_mc == undefined && this.retObject.retTopArray.length > 0)
               {
                  var i = 0;
                  while(i < this.retObject.retTopArray.length)
                  {
                     this.retObject.retTopArray[i].gotoAndStop(1);
                     i++;
                  }
                  this.retObject.retTopArray = [];
               }
               if((this.topPlace == undefined || this.topPlace._currentframe != 1) && this.fieldMask_mc.first_mc != undefined)
               {
                  this.drawRect(this.fieldMask_mc,this.fieldMask_mc.first_mc._x,this.fieldMask_mc.first_mc._y,this.fieldMask_mc.first_mc._width,this.fieldMask_mc.first_mc._height);
                  this.fieldMask_mc.first_mc.removeMovieClip();
                  var clearedPlaces = 0;
                  var i = 0;
                  while(i < this.retObject.retTopArray.length)
                  {
                     this.retObject.retTopArray[i].gotoAndStop(4);
                     clearedPlaces++;
                     i++;
                  }
                  _root.field.setCleared(_root.field.getCleared() + Math.round(clearedPlaces / (this.XSteps * this.YSteps) * 100));
                  _root.field.setPoints(clearedPlaces);
                  this.retObject.retTopArray = [];
               }
               else if(this.topPlace != undefined && this.topPlace._currentframe == 1 && this.fieldMask_mc.first_mc == undefined)
               {
                  error1 = true;
               }
               if(this.bottomPlace != undefined && this.bottomPlace._currentframe == 1 && this.fieldMask_mc.second_mc != undefined)
               {
                  this.bottomPlace.gotoAndStop(2);
                  this.retObject.retBottomArray.push(this.bottomPlace);
                  this.fieldMask_mc.second_mc._height += this.bottomPlace._height;
                  this.bottomPlace = eval(this.bottomPlace._parent + ".place_X" + this.bottomPlace.X + "Y" + (this.bottomPlace.Y - 1));
               }
               else if(this.bottomPlace != undefined && this.fieldMask_mc.second_mc == undefined && this.retObject.retBottomArray.length > 0)
               {
                  var i = 0;
                  while(i < this.retObject.retBottomArray.length)
                  {
                     this.retObject.retBottomArray[i].gotoAndStop(1);
                     i++;
                  }
                  this.retObject.retBottomArray = [];
               }
               if((this.bottomPlace == undefined || this.bottomPlace._currentframe != 1) && this.fieldMask_mc.second_mc != undefined)
               {
                  this.drawRect(this.fieldMask_mc,this.fieldMask_mc.second_mc._x,this.fieldMask_mc.second_mc._y,this.fieldMask_mc.second_mc._width,this.fieldMask_mc.second_mc._height);
                  this.fieldMask_mc.second_mc.removeMovieClip();
                  var clearedPlaces = 0;
                  var i = 0;
                  while(i < this.retObject.retBottomArray.length)
                  {
                     this.retObject.retBottomArray[i].gotoAndStop(4);
                     clearedPlaces++;
                     i++;
                  }
                  _root.field.setCleared(_root.field.getCleared() + Math.round(clearedPlaces / (this.XSteps * this.YSteps) * 100));
                  _root.field.setPoints(clearedPlaces);
                  this.retObject.retBottomArray = [];
               }
               else if(this.bottomPlace != undefined && this.bottomPlace._currentframe == 1 && this.fieldMask_mc.second_mc == undefined)
               {
                  error2 = true;
               }
               var bool = this.fieldMask_mc.second_mc == undefined && this.fieldMask_mc.first_mc == undefined;
               if(bool)
               {
                  this.fieldObject.isClearing = false;
                  delete this.onEnterFrame;
                  delete this.topPlace;
                  delete this.bottomPlace;
                  delete this.leftPlace;
                  delete this.rightPlace;
                  delete this.counter;
                  delete this.place;
                  delete this.clearingSpeed;
                  var i = 0;
                  while(i < this.ballsArray.length)
                  {
                     this.ballsArray[i].setHitLinesArray([]);
                     this.ballsArray[i].setIsClearing(false);
                     i++;
                  }
                  if(!error1 || !error2)
                  {
                     delete this.onEnterFrame;
                     this.checkField(_root.field_mc,this.ballsArray);
                  }
               }
               break;
            case 2:
               if(this.leftPlace != undefined && this.leftPlace._currentframe == 1 && this.fieldMask_mc.first_mc != undefined)
               {
                  this.leftPlace.gotoAndStop(3);
                  this.retObject.retTopArray.push(this.leftPlace);
                  this.fieldMask_mc.first_mc._x = this.leftPlace._x;
                  this.fieldMask_mc.first_mc._width += this.leftPlace._width;
                  this.leftPlace = eval(this.leftPlace._parent + ".place_X" + (this.leftPlace.X - 1) + "Y" + this.leftPlace.Y);
               }
               else if(this.leftPlace != undefined && this.fieldMask_mc.first_mc == undefined && this.retObject.retTopArray.length > 0)
               {
                  var i = 0;
                  while(i < this.retObject.retTopArray.length)
                  {
                     this.retObject.retTopArray[i].gotoAndStop(1);
                     i++;
                  }
                  this.retObject.retTopArray = [];
               }
               if((this.leftPlace == undefined || this.leftPlace._currentframe != 1) && this.fieldMask_mc.first_mc != undefined)
               {
                  this.drawRect(this.fieldMask_mc,this.fieldMask_mc.first_mc._x,this.fieldMask_mc.first_mc._y,this.fieldMask_mc.first_mc._width,this.fieldMask_mc.first_mc._height);
                  this.fieldMask_mc.first_mc.removeMovieClip();
                  var clearedPlaces = 0;
                  var i = 0;
                  while(i < this.retObject.retTopArray.length)
                  {
                     this.retObject.retTopArray[i].gotoAndStop(4);
                     clearedPlaces++;
                     i++;
                  }
                  _root.field.setCleared(_root.field.getCleared() + Math.round(clearedPlaces / (this.XSteps * this.YSteps) * 100));
                  _root.field.setPoints(clearedPlaces);
                  this.retObject.retTopArray = [];
               }
               else if(this.leftPlace != undefined && this.leftPlace._currentframe == 1 && this.fieldMask_mc.first_mc == undefined)
               {
                  error1 = true;
               }
               if(this.rightPlace != undefined && this.rightPlace._currentframe == 1 && this.fieldMask_mc.second_mc != undefined)
               {
                  this.rightPlace.gotoAndStop(2);
                  this.retObject.retBottomArray.push(this.rightPlace);
                  this.fieldMask_mc.second_mc._width += this.rightPlace._width;
                  this.rightPlace = eval(this.rightPlace._parent + ".place_X" + (this.rightPlace.X + 1) + "Y" + this.rightPlace.Y);
               }
               else if(this.rightPlace != undefined && this.fieldMask_mc.second_mc == undefined && this.retObject.retBottomArray.length > 0)
               {
                  var i = 0;
                  while(i < this.retObject.retBottomArray.length)
                  {
                     this.retObject.retBottomArray[i].gotoAndStop(1);
                     i++;
                  }
                  this.retObject.retBottomArray = [];
               }
               if((this.rightPlace == undefined || this.rightPlace._currentframe != 1) && this.fieldMask_mc.second_mc != undefined)
               {
                  this.drawRect(this.fieldMask_mc,this.fieldMask_mc.second_mc._x,this.fieldMask_mc.second_mc._y,this.fieldMask_mc.second_mc._width,this.fieldMask_mc.second_mc._height);
                  this.fieldMask_mc.second_mc.removeMovieClip();
                  var clearedPlaces = 0;
                  var i = 0;
                  while(i < this.retObject.retBottomArray.length)
                  {
                     this.retObject.retBottomArray[i].gotoAndStop(4);
                     clearedPlaces++;
                     i++;
                  }
                  _root.field.setCleared(_root.field.getCleared() + Math.round(clearedPlaces / (this.XSteps * this.YSteps) * 100));
                  _root.field.setPoints(clearedPlaces);
                  this.retObject.retBottomArray = [];
               }
               else if(this.rightPlace != undefined && this.rightPlace._currentframe == 1 && this.fieldMask_mc.second_mc == undefined)
               {
                  error2 = true;
               }
               var bool = this.fieldMask_mc.second_mc == undefined && this.fieldMask_mc.first_mc == undefined;
               if(bool)
               {
                  this.fieldObject.isClearing = false;
                  delete this.onEnterFrame;
                  delete this.topPlace;
                  delete this.bottomPlace;
                  delete this.leftPlace;
                  delete this.rightPlace;
                  delete this.counter;
                  delete this.place;
                  delete this.clearingSpeed;
                  var i = 0;
                  while(i < this.ballsArray.length)
                  {
                     this.ballsArray[i].setHitLinesArray([]);
                     this.ballsArray[i].setIsClearing(false);
                     i++;
                  }
                  if(!error1 || !error2)
                  {
                     delete this.onEnterFrame;
                     this.checkField(_root.field_mc,this.ballsArray);
                  }
               }
            default:
               return;
         }
      };
   }
   function getCoeff()
   {
   }
   function checkField(mc_mc, ballsArray)
   {
      var curPlace_mc = null;
      var newPlace_mc = null;
      var curArray = new Array();
      var chessArray = new Array();
      var curX = null;
      var curY = null;
      var counter = 0;
      var cycle = null;
      var YS = 1;
      while(YS <= this.YSteps)
      {
         var XS = 1;
         while(XS <= this.XSteps)
         {
            curPlace_mc = eval(mc_mc + ".place_X" + XS + "Y" + YS);
            if(curPlace_mc._currentframe == 4)
            {
               curPlace_mc.pos = 2;
            }
            else
            {
               curPlace_mc.pos = 0;
            }
            XS++;
         }
         YS++;
      }
      var YS = 1;
      while(YS <= this.YSteps)
      {
         var XS = 1;
         while(XS <= this.XSteps)
         {
            curPlace_mc = eval(mc_mc + ".place_X" + XS + "Y" + YS);
            if(curPlace_mc.pos == 0)
            {
               if(curPlace_mc.pos == 0)
               {
                  curArray = new Array();
                  curArray.push(curPlace_mc);
                  curPlace_mc.pos = 1;
                  cycle = curArray.length;
                  var i = 0;
                  while(i < cycle)
                  {
                     curX = curArray[i].X;
                     curY = curArray[i].Y;
                     var counter = 0;
                     while(counter <= 3)
                     {
                        switch(counter)
                        {
                           case 0:
                              newPlace_mc = eval(mc_mc + ".place_X" + curX + "Y" + (curY + 1));
                              break;
                           case 1:
                              newPlace_mc = eval(mc_mc + ".place_X" + (curX + 1) + "Y" + curY);
                              break;
                           case 2:
                              newPlace_mc = eval(mc_mc + ".place_X" + curX + "Y" + (curY - 1));
                              break;
                           case 3:
                              newPlace_mc = eval(mc_mc + ".place_X" + (curX - 1) + "Y" + curY);
                        }
                        if(newPlace_mc.pos == 0 && newPlace_mc != undefined)
                        {
                           newPlace_mc.pos = 1;
                           curArray.push(newPlace_mc);
                           cycle = curArray.length;
                        }
                        counter++;
                     }
                     i++;
                  }
                  _root.createEmptyMovieClip("check_mc",_root.getNextHighestDepth());
                  _root.check_mc._x = _root.field_mc._x;
                  _root.check_mc._y = _root.field_mc._y;
                  var j = 0;
                  while(j < curArray.length)
                  {
                     this.drawRect(_root.check_mc,curArray[j]._x,curArray[j]._y,curArray[j]._width,curArray[j]._height);
                     j++;
                  }
                  var isHited = false;
                  var ind = 0;
                  while(ind < ballsArray.length)
                  {
                     if(_root.check_mc.hitTest(ballsArray[ind]._x,ballsArray[ind]._y,true))
                     {
                        isHited = true;
                     }
                     ind++;
                  }
                  var clearedPlaces = 0;
                  if(!isHited)
                  {
                     var j = 0;
                     while(j < curArray.length)
                     {
                        this.drawRect(_root.fieldMask_mc,curArray[j]._x,curArray[j]._y,curArray[j]._width,curArray[j]._height);
                        curArray[j].gotoAndStop(4);
                        clearedPlaces++;
                        j++;
                     }
                  }
                  _root.field.setCleared(_root.field.getCleared() + Math.round(clearedPlaces / (this.XSteps * this.YSteps) * 100));
                  _root.field.setPoints(clearedPlaces);
                  _root.check_mc.clear();
               }
            }
            XS++;
         }
         YS++;
      }
      _root.check_mc.removeMovieClip();
      _root.destroy_snd.start(0,1);
   }
   function isInArray(_Item, _Arr)
   {
      var _loc1_ = "- ";
      _loc1_ = _Arr.join(" - ");
      _loc1_ += " -";
      if(_loc1_.indexOf(String(_Item),0) == -1)
      {
         return false;
      }
      return true;
   }
   function drawRect(mc_mc, x0, y0, width, height)
   {
      mc_mc.lineStyle(0,0,0);
      mc_mc.moveTo(x0,y0);
      mc_mc.beginFill(16776960,60);
      mc_mc.lineTo(x0 + width,y0);
      mc_mc.lineTo(x0 + width,y0 + height);
      mc_mc.lineTo(x0,y0 + height);
      mc_mc.lineTo(x0,y0);
      mc_mc.endFill();
   }
   function drawForm(mc_mc, coordsArray)
   {
      mc_mc.lineStyle(0,0,0);
      mc_mc.moveTo(coordsArray[0][0],coordsArray[0][1]);
      mc_mc.beginFill(16776960,60);
      var _loc1_ = 1;
      while(_loc1_ < coordsArray.length)
      {
         mc_mc.lineTo(coordsArray[_loc1_][0],coordsArray[_loc1_][1]);
         _loc1_ = _loc1_ + 1;
      }
      mc_mc.lineTo(coordsArray[0][0],coordsArray[0][1]);
      mc_mc.endFill();
   }
   function mirrorAngle(_Angle, _DirectAngle)
   {
      return - _Angle + _DirectAngle;
   }
   function getLevel()
   {
      return this.level;
   }
   function setLevel(_Level)
   {
      this.level = _Level;
      this.setNumbOfBallsInLevel(this.level + 1);
      this.setCleared(0);
      this.setLives(this.numbOfBallsInLevel);
      this.setTime(1500 + this.level * 250);
   }
   function getPause()
   {
      return this.isPause;
   }
   function setPause(_Pause)
   {
      this.isPause = _Pause;
   }
   function setGameOver()
   {
      _root.attachMovie("goWin","gameOver_mc",_root.getNextHighestDepth());
      _root.mouse_mc.removeMovieClip();
   }
   function setFinish()
   {
      _root.attachMovie("finishWin","finish_mc",_root.getNextHighestDepth());
      _root.mouse_mc.removeMovieClip();
      delete _root.onMouseMove;
      delete _root.onMouseWheel;
      Mouse.show();
   }
   function setCompleted()
   {
      if(_root.completed_mc == undefined)
      {
         _root.attachMovie("completedWin","completed_mc",_root.getNextHighestDepth());
      }
      else
      {
         _root.completed_mc._visible = true;
      }
      _root.completed_mc.gotoAndPlay(1);
      _root.field.stopBalls();
      _root.field.setPause(true);
   }
   function getPoints()
   {
      return this.points;
   }
   function setPoints(_numbOfClearingPlaces)
   {
      var _loc2_ = null;
      switch(this.getLevel())
      {
         case 1:
         case 2:
         case 3:
            _loc2_ = 1;
            break;
         case 4:
         case 5:
         case 6:
            _loc2_ = 2;
            break;
         case 7:
         case 8:
         case 9:
            _loc2_ = 3;
            break;
         case 10:
         case 11:
         case 12:
            _loc2_ = 4;
            break;
         case 13:
         case 14:
         case 15:
            _loc2_ = 5;
      }
      this.points += _loc2_ * _numbOfClearingPlaces;
   }
   function getLives()
   {
      return this.lives;
   }
   function setLives(_Lives)
   {
      this.lives = _Lives;
   }
   function setIsClearing(_IsClearing)
   {
      this.isClearing = _IsClearing;
   }
   function getTime()
   {
      return this.time;
   }
   function setTime(_Time)
   {
      this.time = _Time;
   }
   function getCleared()
   {
      return this.cleared;
   }
   function setCleared(_Cleared)
   {
      this.cleared = _Cleared;
   }
   function getNumbOfBallsInLevel()
   {
      return this.numbOfBallsInLevel;
   }
   function setNumbOfBallsInLevel(_Numb)
   {
      if(_Numb == undefined)
      {
         this.numbOfBallsInLevel = this.level;
      }
      else
      {
         this.numbOfBallsInLevel = _Numb;
      }
   }
   function destructor()
   {
      _root.mouse_mc.removeMovieClip();
      delete _root.onMouseMove;
      delete _root.onMouseWheel;
      Mouse.show();
      _root.clearedZone_mc.swapDepths(_root.clearedZone_mc.oldDepth);
      _root.gameListener_mc.removeMovieClip();
      this.removeBalls();
      this.field_mc.removeMovieClip();
      this.fieldMask_mc.removeMovieClip();
   }
}
