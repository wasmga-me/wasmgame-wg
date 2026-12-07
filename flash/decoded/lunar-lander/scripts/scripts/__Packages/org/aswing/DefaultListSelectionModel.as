class org.aswing.DefaultListSelectionModel extends org.aswing.EventDispatcher implements org.aswing.ListSelectionModel
{
   var addEventListener;
   var anchorIndex;
   var createEventObj;
   var dispatchEvent;
   var leadIndex;
   var maxIndex;
   var minIndex;
   var selectionMode;
   var value;
   static var SINGLE_SELECTION = 0;
   static var MULTIPLE_SELECTION = 1;
   static var ON_SELECTION_CHANGED = "onSelectionChanged";
   static var MIN = -1;
   static var MAX = 1.7976931348623157e+308;
   function DefaultListSelectionModel()
   {
      super();
      this.value = [];
      this.minIndex = MAX;
      this.maxIndex = MIN;
      this.anchorIndex = -1;
      this.leadIndex = -1;
      this.selectionMode = MULTIPLE_SELECTION;
   }
   function setSelectionInterval(index0, index1)
   {
      if(index0 < 0 || index1 < 0)
      {
         return undefined;
      }
      if(this.getSelectionMode() == SINGLE_SELECTION)
      {
         index0 = index1;
      }
      this.updateLeadAnchorIndices(index0,index1);
      var _loc4_ = Math.min(index0,index1);
      var _loc3_ = Math.max(index0,index1);
      var _loc5_ = false;
      var _loc2_;
      if(_loc4_ == this.minIndex && _loc3_ == this.maxIndex)
      {
         _loc2_ = _loc4_;
         while(_loc2_ <= _loc3_)
         {
            if(this.value[_loc2_] != true)
            {
               _loc5_ = true;
               break;
            }
            _loc2_ = _loc2_ + 1;
         }
      }
      else
      {
         _loc5_ = true;
      }
      if(_loc5_)
      {
         this.minIndex = _loc4_;
         this.maxIndex = _loc3_;
         this.clearSelectionImp();
         _loc2_ = this.minIndex;
         while(_loc2_ <= this.maxIndex)
         {
            this.value[_loc2_] = true;
            _loc2_ = _loc2_ + 1;
         }
         this.fireListSelectionEvent(_loc4_,_loc3_);
      }
   }
   function addSelectionInterval(index0, index1)
   {
      if(index0 < 0 || index1 < 0)
      {
         return undefined;
      }
      if(this.getSelectionMode() == SINGLE_SELECTION)
      {
         this.setSelectionInterval(index0,index1);
         return undefined;
      }
      this.updateLeadAnchorIndices(index0,index1);
      var _loc4_ = Math.min(index0,index1);
      var _loc3_ = Math.max(index0,index1);
      var _loc5_ = false;
      var _loc2_ = _loc4_;
      while(_loc2_ <= _loc3_)
      {
         if(this.value[_loc2_] != true)
         {
            this.value[_loc2_] = true;
            _loc5_ = true;
         }
         _loc2_ = _loc2_ + 1;
      }
      this.minIndex = Math.min(_loc4_,this.minIndex);
      this.maxIndex = Math.max(_loc3_,this.maxIndex);
      if(_loc5_)
      {
         this.fireListSelectionEvent(_loc4_,_loc3_);
      }
   }
   function removeSelectionInterval(index0, index1)
   {
      if(index0 < 0 || index1 < 0)
      {
         return undefined;
      }
      var _loc4_ = Math.min(index0,index1);
      var _loc3_ = Math.max(index0,index1);
      _loc4_ = Math.max(_loc4_,this.minIndex);
      _loc3_ = Math.min(_loc3_,this.maxIndex);
      if(_loc4_ > _loc3_)
      {
         return undefined;
      }
      this.updateLeadAnchorIndices(index0,index1);
      if(_loc4_ == this.minIndex && _loc3_ == this.maxIndex)
      {
         this.clearSelection();
         return undefined;
      }
      if(!(_loc4_ > this.minIndex && _loc3_ < this.maxIndex))
      {
         if(_loc4_ > this.minIndex && _loc3_ == this.maxIndex)
         {
            this.maxIndex = _loc4_ - 1;
         }
         else
         {
            this.minIndex = _loc3_ + 1;
         }
      }
      var _loc2_ = _loc4_;
      while(_loc2_ <= _loc3_)
      {
         this.value[_loc2_] = undefined;
         _loc2_ = _loc2_ + 1;
      }
      this.fireListSelectionEvent(_loc4_,_loc3_);
   }
   function getMinSelectionIndex()
   {
      if(this.isSelectionEmpty())
      {
         return -1;
      }
      return this.minIndex;
   }
   function getMaxSelectionIndex()
   {
      return this.maxIndex;
   }
   function isSelectedIndex(index)
   {
      return this.value[index] == true;
   }
   function updateLeadAnchorIndices(anchor, lead)
   {
      this.anchorIndex = anchor;
      this.leadIndex = lead;
   }
   function getAnchorSelectionIndex()
   {
      return this.anchorIndex;
   }
   function setAnchorSelectionIndex(index)
   {
      this.anchorIndex = index;
   }
   function getLeadSelectionIndex()
   {
      return this.leadIndex;
   }
   function setLeadSelectionIndex(index)
   {
      this.leadIndex = index;
   }
   function clearSelection()
   {
      var _loc2_;
      if(!this.isSelectionEmpty())
      {
         _loc2_ = this.maxIndex;
         this.minIndex = MAX;
         this.maxIndex = MIN;
         this.clearSelectionImp();
         this.fireListSelectionEvent(0,_loc2_);
      }
   }
   function clearSelectionImp()
   {
      this.value = [];
   }
   function isSelectionEmpty()
   {
      return this.minIndex > this.maxIndex;
   }
   function insertIndexInterval(index, length, before)
   {
      var _loc2_ = !before ? index + 1 : index;
      var _loc9_ = _loc2_ + length - 1;
      var _loc6_ = false;
      if(!this.isSelectionEmpty())
      {
         if(this.minIndex >= _loc2_)
         {
            this.minIndex += length;
            this.maxIndex += length;
            _loc6_ = true;
         }
         else if(this.maxIndex >= _loc2_)
         {
            if(_loc2_ > this.minIndex && _loc2_ <= this.maxIndex)
            {
               this.maxIndex += length;
               _loc6_ = true;
            }
         }
      }
      var _loc10_;
      if(_loc6_)
      {
         if(_loc2_ == 0)
         {
            this.value = new Array(length).concat(this.value);
         }
         else
         {
            _loc10_ = this.value.splice(_loc2_);
            this.value = this.value.concat(new Array(length)).concat(_loc10_);
         }
      }
      var _loc4_ = this.leadIndex;
      if(_loc4_ > index || before && _loc4_ == index)
      {
         _loc4_ = this.leadIndex + length;
      }
      var _loc5_ = this.anchorIndex;
      if(_loc5_ > index || before && _loc5_ == index)
      {
         _loc5_ = this.anchorIndex + length;
      }
      if(_loc4_ != this.leadIndex || _loc5_ != this.anchorIndex)
      {
         this.updateLeadAnchorIndices(_loc5_,_loc4_);
      }
      if(_loc6_)
      {
         this.fireListSelectionEvent(_loc2_,_loc9_ + length);
      }
   }
   function removeIndexInterval(index0, index1)
   {
      var _loc3_ = Math.min(index0,index1);
      var _loc5_ = Math.max(index0,index1);
      var _loc4_ = _loc5_ - _loc3_ + 1;
      var _loc8_ = true;
      var _loc2_;
      if(this.isSelectionEmpty())
      {
         _loc8_ = false;
      }
      else if(this.minIndex >= _loc3_ && this.maxIndex <= _loc5_)
      {
         this.minIndex = MAX;
         this.maxIndex = MIN;
         this.clearSelectionImp();
      }
      else if(this.maxIndex < _loc3_)
      {
         this.value.splice(_loc3_,_loc4_);
      }
      else if(this.minIndex > _loc5_)
      {
         this.value.splice(_loc3_,_loc4_);
         this.minIndex -= _loc4_;
         this.maxIndex -= _loc4_;
      }
      else if(this.minIndex < _loc3_ && this.maxIndex >= _loc3_ && this.maxIndex <= _loc5_)
      {
         this.value.splice(_loc3_,_loc4_);
         _loc2_ = _loc3_ - 1;
         while(_loc2_ >= this.minIndex)
         {
            this.maxIndex = _loc2_;
            if(this.value[_loc2_] == true)
            {
               break;
            }
            _loc2_ = _loc2_ - 1;
         }
      }
      else if(this.minIndex >= _loc3_ && this.maxIndex > _loc5_)
      {
         this.value.splice(_loc3_,_loc4_);
         this.maxIndex -= _loc4_;
         _loc2_ = _loc3_ - 1;
         while(_loc2_ <= this.maxIndex)
         {
            this.minIndex = _loc2_;
            if(this.value[_loc2_] == true)
            {
               break;
            }
            _loc2_ = _loc2_ + 1;
         }
      }
      else if(this.minIndex < _loc3_ && this.maxIndex > _loc5_)
      {
         this.value.splice(_loc3_,_loc4_);
         this.maxIndex -= _loc4_;
      }
      else
      {
         _loc8_ = false;
      }
      var _loc6_ = this.leadIndex;
      if(!(_loc6_ == 0 && _loc3_ == 0))
      {
         if(_loc6_ > _loc5_)
         {
            _loc6_ = this.leadIndex - _loc4_;
         }
         else if(_loc6_ >= _loc3_)
         {
            _loc6_ = _loc3_ - 1;
         }
      }
      var _loc7_ = this.anchorIndex;
      if(!(_loc7_ == 0 && _loc3_ == 0))
      {
         if(_loc7_ > _loc5_)
         {
            _loc7_ = this.anchorIndex - _loc4_;
         }
         else if(_loc7_ >= _loc3_)
         {
            _loc7_ = _loc3_ - 1;
         }
      }
      if(_loc6_ != this.leadIndex || _loc7_ != this.anchorIndex)
      {
         this.updateLeadAnchorIndices(_loc7_,_loc6_);
      }
      if(_loc8_)
      {
         this.fireListSelectionEvent(_loc3_,_loc5_ + _loc4_);
      }
   }
   function setSelectionMode(selectionMode)
   {
      this.selectionMode = selectionMode;
   }
   function getSelectionMode()
   {
      return this.selectionMode;
   }
   function addListSelectionListener(func, obj)
   {
      return this.addEventListener(ON_SELECTION_CHANGED,func,obj);
   }
   function fireListSelectionEvent(firstIndex, lastIndex)
   {
      this.dispatchEvent(this.createEventObj(ON_SELECTION_CHANGED,firstIndex,lastIndex));
   }
   function toString()
   {
      return "DefaultListSelectionModel[]";
   }
}
