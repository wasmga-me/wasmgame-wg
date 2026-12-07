class PathFinder
{
   var mapH;
   var mapStatus;
   var mapW;
   var openList;
   function PathFinder()
   {
   }
   function FindPath(map, startY, startX, endY, endX)
   {
      var _loc17_ = 10;
      var _loc14_ = 14;
      var _loc16_ = true;
      var _loc15_ = false;
      this.mapH = map.length;
      this.mapW = map[0].length;
      this.mapStatus = new Array();
      var _loc13_ = 0;
      while(_loc13_ < this.mapH)
      {
         this.mapStatus[_loc13_] = new Array();
         _loc13_ = _loc13_ + 1;
      }
      if(startY == undefined)
      {
         return "ERROR: No starting point";
      }
      if(endY == undefined)
      {
         return "ERROR: No ending point";
      }
      this.openList = new Array();
      this.openSquare(startY,startX,undefined,0);
      var _loc9_;
      var _loc10_;
      var _loc3_;
      var _loc2_;
      var _loc4_;
      var _loc7_;
      var _loc5_;
      var _loc8_;
      while(this.openList.length > 0 && !this.isClosed(endY,endX))
      {
         _loc13_ = this.nearerSquare();
         _loc9_ = this.openList[_loc13_][0];
         _loc10_ = this.openList[_loc13_][1];
         this.closeSquare(_loc9_,_loc10_);
         _loc3_ = _loc9_ + 1;
         while(_loc3_ >= _loc9_ - 1)
         {
            _loc2_ = _loc10_ - 1;
            while(_loc2_ <= _loc10_ + 1)
            {
               if(_loc3_ >= 0 && _loc3_ < this.mapH && _loc2_ >= 0 && _loc2_ < this.mapW && !(_loc3_ == _loc9_ && _loc2_ == _loc10_) && (_loc16_ || _loc3_ == _loc9_ || _loc2_ == _loc10_))
               {
                  _loc4_ = true;
                  if(!_loc15_ && _loc3_ != _loc9_ && _loc2_ != _loc10_)
                  {
                     if(map[_loc3_][_loc10_].cost == 0)
                     {
                        _loc4_ = false;
                     }
                     else if(map[_loc9_][_loc2_].cost == 0)
                     {
                        _loc4_ = false;
                     }
                  }
                  if(_loc4_ && map[_loc3_][_loc2_].cost != 0)
                  {
                     if(!this.isClosed(_loc3_,_loc2_))
                     {
                        if(this.mapStatus[_loc9_][_loc10_].movementCost == undefined)
                        {
                           _loc7_ = 0;
                        }
                        else
                        {
                           _loc7_ = this.mapStatus[_loc9_][_loc10_].movementCost;
                        }
                        _loc5_ = _loc7_ + (!(_loc3_ == _loc9_ || _loc2_ == _loc10_) ? _loc14_ : _loc17_) * map[_loc3_][_loc2_].cost;
                        if(this.isOpen(_loc3_,_loc2_))
                        {
                           if(_loc5_ < this.mapStatus[_loc3_][_loc2_].movementCost)
                           {
                              this.openSquare(_loc3_,_loc2_,[_loc9_,_loc10_],_loc5_,undefined,true);
                           }
                        }
                        else
                        {
                           _loc8_ = (Math.abs(_loc3_ - endY) + Math.abs(_loc2_ - endX)) * 10;
                           this.openSquare(_loc3_,_loc2_,[_loc9_,_loc10_],_loc5_,_loc8_,false);
                        }
                     }
                  }
               }
               _loc2_ = _loc2_ + 1;
            }
            _loc3_ = _loc3_ - 1;
         }
      }
      var _loc23_ = this.isClosed(endY,endX);
      var _loc20_;
      var _loc18_;
      var _loc19_;
      if(_loc23_)
      {
         _loc20_ = new Array();
         _loc9_ = endY;
         _loc10_ = endX;
         while(_loc9_ != startY || _loc10_ != startX)
         {
            _loc20_.push([_loc9_,_loc10_,this.mapStatus[_loc9_][_loc10_].movementCost]);
            _loc18_ = this.mapStatus[_loc9_][_loc10_].parent[0];
            _loc19_ = this.mapStatus[_loc9_][_loc10_].parent[1];
            _loc9_ = _loc18_;
            _loc10_ = _loc19_;
         }
         _loc20_.push([startY,startX]);
         return _loc20_;
      }
      return undefined;
   }
   function isOpen(y, x)
   {
      return this.mapStatus[y][x].open;
   }
   function isClosed(y, x)
   {
      return this.mapStatus[y][x].closed;
   }
   function nearerSquare()
   {
      var _loc5_ = 999999;
      var _loc6_ = 0;
      var _loc3_;
      var _loc4_;
      var _loc2_ = this.openList.length;
      while(_loc2_-- > 0)
      {
         _loc4_ = this.mapStatus[this.openList[_loc2_][0]][this.openList[_loc2_][1]];
         _loc3_ = _loc4_.heuristic + _loc4_.movementCost;
         if(_loc3_ <= _loc5_)
         {
            _loc5_ = _loc3_;
            _loc6_ = _loc2_;
         }
      }
      return _loc6_;
   }
   function closeSquare(y, x)
   {
      var _loc3_ = this.openList.length;
      var _loc2_ = 0;
      while(_loc2_ < _loc3_)
      {
         if(this.openList[_loc2_][0] == y)
         {
            if(this.openList[_loc2_][1] == x)
            {
               this.openList.splice(_loc2_,1);
               break;
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      this.mapStatus[y][x].open = false;
      this.mapStatus[y][x].closed = true;
   }
   function openSquare(y, x, parent, movementCost, heuristic, replacing)
   {
      if(!replacing)
      {
         this.openList.push([y,x]);
         this.mapStatus[y][x] = {heuristic:heuristic,open:true,closed:false};
      }
      this.mapStatus[y][x].parent = parent;
      this.mapStatus[y][x].movementCost = movementCost;
   }
}
