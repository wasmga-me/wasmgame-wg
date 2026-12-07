class FloodPath
{
   function FloodPath()
   {
   }
   function Go(cells, startCell, endCells, LR)
   {
      this.ClearMoveCosts(cells,LR);
      this.FloodCells(cells,endCells,LR);
      if(startCell.tmpMoveCost == 0)
      {
         return false;
      }
      with(_root.game)
      {
         var i = 0;
         while(i < creeps.length)
         {
            var cr = creeps[i];
            if(!cr.entering && !cr.dead)
            {
               var c = cells[int((cr.nextY - startY) / gridSize)][int((cr.nextX - startX) / gridSize)];
               if(c && c.tmpMoveCost == 0)
               {
                  trace(i + ":" + c.row + "," + c.col);
                  return false;
               }
            }
            i++;
         }
      }
      this.UpdateMoveCosts(cells,endCells,LR);
      return true;
   }
   static function CreateBestChildren(cells, c, LR)
   {
      var _loc13_ = cells.length;
      var _loc12_ = cells[0].length;
      var _loc8_;
      var _loc3_ = !LR ? c.moveCostUD : c.moveCostLR;
      if(_loc3_ == -1)
      {
         return undefined;
      }
      var _loc10_ = _loc3_;
      var _loc4_ = c.row - 1;
      var _loc1_;
      var _loc6_;
      var _loc7_;
      var _loc5_;
      while(_loc4_ < c.row + 2)
      {
         _loc1_ = c.col - 1;
         while(_loc1_ < c.col + 2)
         {
            if(!(_loc4_ < 0 || _loc4_ >= _loc13_ || _loc1_ < 0 || _loc1_ >= _loc12_ || _loc4_ == c.row && _loc1_ == c.col))
            {
               _loc6_ = true;
               _loc7_ = 1;
               if(_loc4_ != c.row && _loc1_ != c.col)
               {
                  _loc7_ = 0.7;
                  if(cells[_loc4_][c.col].cost == 0)
                  {
                     _loc6_ = false;
                  }
                  else if(cells[c.row][_loc1_].cost == 0)
                  {
                     _loc6_ = false;
                  }
               }
               if(_loc6_)
               {
                  _loc5_ = cells[_loc4_][_loc1_];
                  _loc3_ = !LR ? _loc5_.moveCostUD : _loc5_.moveCostLR;
                  if(_loc3_ != 0)
                  {
                     if(_loc3_ == -1)
                     {
                        return [];
                     }
                     _loc3_ -= _loc7_;
                     if(_loc3_ == _loc10_)
                     {
                        _loc8_.push(_loc5_);
                     }
                     else if(_loc3_ < _loc10_)
                     {
                        _loc8_ = [];
                        _loc8_.push(_loc5_);
                        _loc10_ = _loc3_;
                     }
                  }
               }
            }
            _loc1_ = _loc1_ + 1;
         }
         _loc4_ = _loc4_ + 1;
      }
      if(LR)
      {
         c.bestChildrenLR = _loc8_;
      }
      else
      {
         c.bestChildrenUD = _loc8_;
      }
   }
   function FloodCells(cells, endCells, LR)
   {
      var _loc12_;
      var _loc11_ = new Array();
      var _loc14_ = cells.length;
      var _loc13_ = cells[0].length;
      _loc11_ = endCells.concat();
      _loc11_.reverse();
      var _loc5_ = 0;
      while(_loc5_ < endCells.length)
      {
         if(LR)
         {
            endCells[_loc5_].moveCostLR = -1;
         }
         else
         {
            endCells[_loc5_].moveCostUD = -1;
         }
         endCells[_loc5_].tmpMoveCost = -1;
         _loc5_ = _loc5_ + 1;
      }
      var _loc1_;
      var _loc8_;
      var _loc3_;
      var _loc2_;
      var _loc4_;
      var _loc6_;
      var _loc7_;
      var _loc9_;
      while(_loc11_.length > 0)
      {
         _loc12_ = _loc11_;
         _loc11_ = new Array();
         while(_loc12_.length)
         {
            _loc1_ = _loc12_.pop();
            _loc8_ = _loc1_.tmpMoveCost;
            if(_loc8_ == -1)
            {
               _loc8_ = 0;
            }
            _loc1_.pathVisited = true;
            _loc5_ = 0;
            _loc3_ = _loc1_.row - 1;
            while(_loc3_ < _loc1_.row + 2)
            {
               _loc2_ = _loc1_.col - 1;
               while(_loc2_ < _loc1_.col + 2)
               {
                  _loc5_ = _loc5_ + 1;
                  if(!(_loc3_ < 0 || _loc3_ >= _loc14_ || _loc2_ < 0 || _loc2_ >= _loc13_ || _loc3_ == _loc1_.row && _loc2_ == _loc1_.col))
                  {
                     _loc4_ = cells[_loc3_][_loc2_];
                     if(!_loc4_.pathVisited && _loc4_.cost == 1 && _loc4_.tmpMoveCost != -1)
                     {
                        _loc6_ = true;
                        if(_loc3_ != _loc1_.row && _loc2_ != _loc1_.col)
                        {
                           if(cells[_loc3_][_loc1_.col].cost == 0)
                           {
                              _loc6_ = false;
                           }
                           else if(cells[_loc1_.row][_loc2_].cost == 0)
                           {
                              _loc6_ = false;
                           }
                        }
                        if(_loc6_)
                        {
                           _loc7_ = _loc4_.tmpMoveCost;
                           _loc9_ = !(_loc5_ == 1 || _loc5_ == 3 || _loc5_ == 7 || _loc5_ == 9) ? 1 : 1.4;
                           if(_loc7_ == 0 || _loc8_ + _loc9_ < _loc7_)
                           {
                              _loc4_.tmpMoveCost = _loc8_ + _loc9_;
                              _loc11_.push(_loc4_);
                           }
                        }
                     }
                  }
                  _loc2_ = _loc2_ + 1;
               }
               _loc3_ = _loc3_ + 1;
            }
         }
         _loc11_.sortOn("tmpMoveCost",Array.NUMERIC | Array.DESCENDING);
      }
   }
   function OpenCell(openCells, cell, LR)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < openCells.length)
      {
         _loc2_ = openCells[_loc1_];
         if(_loc2_.tmpMoveCost > cell.tmpMoveCost)
         {
         }
         _loc1_ = _loc1_ + 1;
      }
   }
   function UpdateMoveCosts(cells, endCells, LR)
   {
      var _loc3_ = 0;
      var _loc2_;
      var _loc1_;
      while(_loc3_ < cells.length)
      {
         _loc2_ = 0;
         while(_loc2_ < cells[_loc3_].length)
         {
            _loc1_ = cells[_loc3_][_loc2_];
            if(LR)
            {
               _loc1_.moveCostLR = _loc1_.tmpMoveCost;
               _loc1_.bestChildrenLR = undefined;
            }
            else
            {
               _loc1_.moveCostUD = _loc1_.tmpMoveCost;
               _loc1_.bestChildrenUD = undefined;
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc3_ = _loc3_ + 1;
      }
   }
   function ClearMoveCosts(cells, LR)
   {
      var _loc3_ = 0;
      var _loc1_;
      var _loc2_;
      while(_loc3_ < cells.length)
      {
         _loc1_ = 0;
         while(_loc1_ < cells[_loc3_].length)
         {
            _loc2_ = cells[_loc3_][_loc1_];
            _loc2_.tmpMoveCost = 0;
            _loc2_.pathVisited = false;
            _loc1_ = _loc1_ + 1;
         }
         _loc3_ = _loc3_ + 1;
      }
   }
}
