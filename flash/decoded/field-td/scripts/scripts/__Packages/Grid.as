class Grid extends MovieClip
{
   var active;
   var cCell;
   var cCol;
   var cRow;
   var cells;
   var cols;
   var dragTower;
   var gotoAlpha;
   var gridSize;
   var hCell;
   var hRange;
   var hTower;
   var rows;
   var showCell;
   var startX;
   var startY;
   function Grid()
   {
      super();
      this.gotoAlpha = 0;
      this._alpha = 0;
      this.active = false;
      this.hCell = _root.attachMovie("hCell","hCell",21);
      this.hCell._visible = false;
      this.hCell._alpha = 50;
      this.showCell = false;
      this.hRange = _root.attachMovie("hRange","hRange",20);
      this.hRange._visible = false;
      this.hRange._alpha = 30;
      this.hTower = _root.attachMovie("hTower","hTower",30);
      this.hTower._alpha = 65;
      this.hTower._visible = false;
      this.hCell.goldChar._visible = false;
   }
   function Init()
   {
      this.rows = _root.game.cellRows;
      this.cols = _root.game.cellCols;
      this.startX = _root.game.startX;
      this.startY = _root.game.startY;
      this.gridSize = _root.game.gridSize;
   }
   function CheckGold()
   {
      if(!this.active)
      {
      }
   }
   function CancelSelect()
   {
      this.hRange._visible = false;
   }
   function SelectTower(t)
   {
      this.hRange._width = this.hRange._height = t.range * 2;
      this.hRange._x = t.topLeftCell.left + this.gridSize;
      this.hRange._y = t.topLeftCell.top + this.gridSize;
      this.hRange._visible = true;
   }
   function ToggleGrid()
   {
      if(!_root.game.gridOn)
      {
         this.gotoAlpha = 0;
      }
      if(_root.game.gridOn)
      {
         this.gotoAlpha = 50;
      }
      this.active = true;
   }
   function FollowTower(t)
   {
      if(!_root.game.gridOn)
      {
         this.gotoAlpha = 50;
         this.active = true;
      }
      this.showCell = true;
      this.dragTower = t;
      this.hCell._width = this.gridSize * t.size - 2;
      this.hCell._height = this.hCell._width;
      this.hRange._width = this.hRange._height = t.range * 2;
      rangeOffset = t._width / 2;
      this.HighlightCell();
      this.CheckGold();
   }
   function StopFollowTower()
   {
      if(!_root.game.gridOn)
      {
         this.gotoAlpha = 0;
         this.active = true;
      }
      this.showCell = false;
      this.hCell._visible = false;
      this.hRange._visible = false;
      this.cRow = -1;
      this.cCol = -1;
      this.hitTest = 4;
      this.dragTower.dragged = false;
      this.dragTower = undefined;
   }
   function onMouseMove()
   {
      if(this.showCell && this._alpha > 0)
      {
         this.HighlightCell();
      }
   }
   function onMouseDown()
   {
      var _loc6_;
      var _loc5_;
      var _loc4_;
      var _loc3_;
      if(this.hitTest == 0)
      {
         _root.game.DropTower(this.dragTower,this.cCell);
      }
      else
      {
         _loc6_ = _root._xmouse;
         _loc5_ = _root._ymouse;
         _loc4_ = int((_loc6_ - this.startX) / this.gridSize);
         _loc3_ = int((_loc5_ - this.startY) / this.gridSize);
         if(this.dragTower)
         {
            if(_loc4_ >= 0 && _loc4_ < this.cols && _loc3_ >= 0 && _loc3_ < this.rows && this.hitTest != 3 && !_root.game.shiftDown)
            {
               _root.game.CancelSelect();
            }
         }
         else
         {
            _root.game.SelectCell(_loc3_,_loc4_);
         }
      }
   }
   function DrawGrid()
   {
      this.clear();
      this.lineStyle(1,11184810);
      var _loc7_ = this.startY + this.rows * this.gridSize;
      var _loc8_ = this.startX + this.cols * this.gridSize;
      this.cells = _root.game.cells;
      var _loc6_ = this.gridSize * 10;
      this.lineStyle(1,16777215,80);
      this.moveTo(this.startX + this.cols / 2 * this.gridSize,this.startY + _loc6_);
      this.lineTo(this.startX + this.cols / 2 * this.gridSize,_loc7_ - _loc6_);
      this.moveTo(this.startX + _loc6_,this.startY + this.rows / 2 * this.gridSize);
      this.lineTo(_loc8_ - _loc6_,this.startY + this.rows / 2 * this.gridSize);
      this.lineStyle(1,16777215,0);
      var _loc5_ = 0;
      var _loc4_;
      var _loc3_;
      while(_loc5_ < this.rows)
      {
         _loc4_ = 0;
         while(_loc4_ < this.cols)
         {
            _loc3_ = this.cells[_loc5_][_loc4_];
            if(_loc3_.barrier && _loc3_.cost == 0)
            {
               this.beginFill(16777215,80);
               this.moveTo(_loc3_.left,_loc3_.top);
               this.lineTo(_loc3_.left + this.gridSize,_loc3_.top);
               this.lineTo(_loc3_.left + this.gridSize,_loc3_.top + this.gridSize);
               this.lineTo(_loc3_.left,_loc3_.top + this.gridSize);
               this.lineTo(_loc3_.left,_loc3_.top);
               this.endFill();
            }
            _loc4_ = _loc4_ + 1;
         }
         _loc5_ = _loc5_ + 1;
      }
      this.cacheAsBitmap = true;
   }
   function DrawMoveCosts()
   {
      var _loc6_;
      trace("DMC");
      var _loc5_ = 0;
      var _loc4_;
      var _loc2_;
      var _loc3_;
      while(_loc5_ < this.rows)
      {
         _loc4_ = 0;
         while(_loc4_ < this.cols)
         {
            _loc2_ = this.cells[_loc5_][_loc4_];
            if(_loc2_.moveCostLR > 0)
            {
               _loc3_ = _loc2_.moveCostLR * 6;
               if(_loc3_ > 254)
               {
                  _loc3_ = 254;
               }
               this.beginFill(255 - _loc3_,80);
               trace(_loc3_);
               this.moveTo(_loc2_.left,_loc2_.top);
               this.lineTo(_loc2_.left + this.gridSize,_loc2_.top);
               this.lineTo(_loc2_.left + this.gridSize,_loc2_.top + this.gridSize);
               this.lineTo(_loc2_.left,_loc2_.top + this.gridSize);
               this.lineTo(_loc2_.left,_loc2_.top);
               this.endFill();
            }
            _loc4_ = _loc4_ + 1;
         }
         _loc5_ = _loc5_ + 1;
      }
   }
   function DrawRanges()
   {
      var _loc3_;
      var _loc5_ = 0;
      var _loc4_;
      var _loc2_;
      while(_loc5_ < this.rows)
      {
         _loc4_ = 0;
         while(_loc4_ < this.cols)
         {
            _loc2_ = this.cells[_loc5_][_loc4_];
            if(_loc2_.rangeTowers.length > 0)
            {
               this.beginFill(16715792,80);
               this.moveTo(_loc2_.left,_loc2_.top);
               this.lineTo(_loc2_.left + this.gridSize,_loc2_.top);
               this.lineTo(_loc2_.left + this.gridSize,_loc2_.top + this.gridSize);
               this.lineTo(_loc2_.left,_loc2_.top + this.gridSize);
               this.lineTo(_loc2_.left,_loc2_.top);
               this.endFill();
               _loc3_ = this["tf:" + _loc5_ + ":" + _loc4_];
               if(_loc3_)
               {
                  _loc3_.text = "" + _loc2_.rangeTowers.length;
               }
               else
               {
                  _loc3_ = this.createTextField("tf:" + _loc5_ + ":" + _loc4_,this.getNextHighestDepth(),_loc2_.left,_loc2_.top,this.gridSize,this.gridSize);
                  _loc3_.text = "" + _loc2_.rangeTowers.length;
               }
            }
            else
            {
               _loc3_ = this["tf:" + _loc5_ + ":" + _loc4_];
               if(_loc3_)
               {
                  _loc3_.removeTextField();
               }
            }
            _loc4_ = _loc4_ + 1;
         }
         _loc5_ = _loc5_ + 1;
      }
   }
   function onEnterFrame()
   {
      if(this.active)
      {
         if(this.gotoAlpha > this._alpha)
         {
            this._alpha += 10;
            if(this.gotoAlpha < this._alpha)
            {
               this.active = false;
            }
         }
         else
         {
            this._alpha -= 10;
            if(this.gotoAlpha > this._alpha)
            {
               this.active = false;
            }
         }
      }
   }
   function HighlightCell()
   {
      var _loc7_;
      var _loc6_ = _root._xmouse;
      var _loc5_ = _root._ymouse;
      var _loc4_ = int((_loc6_ - this.startX) / this.gridSize);
      var _loc3_ = int((_loc5_ - this.startY) / this.gridSize);
      if(_loc4_ < 0 || _loc4_ >= this.cols || _loc3_ < 0 || _loc3_ >= this.rows)
      {
         this.hCell._visible = false;
         this.hRange._visible = false;
         this.cRow = -1;
         this.cCol = -1;
         this.cCell = undefined;
         this.hitTest = 4;
      }
      else
      {
         _loc7_ = _root.game.cells[_loc3_][_loc4_];
         if(_loc5_ < _loc7_.top + this.gridSize / 2)
         {
            this.cRow = _loc3_ - 1;
         }
         else
         {
            this.cRow = _loc3_;
         }
         if(_loc6_ < _loc7_.left + this.gridSize / 2)
         {
            this.cCol = _loc4_ - 1;
         }
         else
         {
            this.cCol = _loc4_;
         }
         if(this.cCol < 0)
         {
            this.cCol = 0;
         }
         if(this.cRow < 0)
         {
            this.cRow = 0;
         }
         if(this.cCol >= this.cols - 1)
         {
            this.cCol = this.cols - 2;
         }
         if(this.cRow >= this.rows - 1)
         {
            this.cRow = this.rows - 2;
         }
         this.cCell = _root.game.cells[this.cRow][this.cCol];
         if(this.showCell)
         {
            this.hCell._x = this.cCell.left;
            this.hCell._y = this.cCell.top;
            this.hCell._visible = true;
         }
         this.hRange._x = this.cCell.left + this.gridSize;
         this.hRange._y = this.cCell.top + this.gridSize;
         this.hRange._visible = true;
         this.hitTest = _root.game.CellHitTest(this.cRow,this.cCol,this.dragTower);
      }
      if(this.hitTest == 0)
      {
         this.hCell.gotoAndStop(1);
      }
      else
      {
         this.hCell.gotoAndStop(2);
      }
   }
}
