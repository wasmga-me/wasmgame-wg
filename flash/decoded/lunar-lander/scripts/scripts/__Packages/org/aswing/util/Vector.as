class org.aswing.util.Vector implements org.aswing.util.List
{
   var _elements;
   static var CASEINSENSITIVE = 1;
   static var DESCENDING = 2;
   static var UNIQUESORT = 4;
   static var RETURNINDEXEDARRAY = 8;
   static var NUMERIC = 16;
   function Vector(arr)
   {
      this._elements = arr == undefined ? new Array() : arr;
   }
   function §each§(operation)
   {
      var _loc2_ = 0;
      while(_loc2_ < this._elements.length)
      {
         operation(this._elements[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
   }
   function eachWithout(obj, operation)
   {
      var _loc2_ = 0;
      while(_loc2_ < this._elements.length)
      {
         if(this._elements[_loc2_] != obj)
         {
            operation(this._elements[_loc2_]);
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function §get§(i)
   {
      return this._elements[i];
   }
   function elementAt(i)
   {
      return eval(i);
   }
   function append(obj, index)
   {
      if(index == undefined)
      {
         this._elements.push(obj);
      }
      else
      {
         this._elements.splice(index,0,obj);
      }
   }
   function appendAll(arr, index)
   {
      if(arr == null || arr.length <= 0)
      {
         return undefined;
      }
      var _loc4_;
      if(index == undefined || index == this._elements.length)
      {
         this._elements = this._elements.concat(arr);
      }
      else if(index == 0)
      {
         this._elements = arr.concat(this._elements);
      }
      else
      {
         _loc4_ = this._elements.splice(index);
         this._elements = this._elements.concat(arr);
         this._elements = this._elements.concat(_loc4_);
      }
   }
   function replaceAt(index, obj)
   {
      if(index < 0 || index >= this.size())
      {
         return undefined;
      }
      var _loc3_ = this._elements[index];
      this._elements[index] = obj;
      return _loc3_;
   }
   function removeAt(index)
   {
      if(index < 0 || index >= this.size())
      {
         return undefined;
      }
      var _loc3_ = this._elements[index];
      this._elements.splice(index,1);
      return _loc3_;
   }
   function remove(obj)
   {
      var _loc2_ = this.indexOf(obj);
      if(_loc2_ >= 0)
      {
         return this.removeAt(_loc2_);
      }
      return undefined;
   }
   function removeRange(fromIndex, toIndex)
   {
      fromIndex = Math.max(0,fromIndex);
      toIndex = Math.min(toIndex,this._elements.length - 1);
      if(fromIndex > toIndex)
      {
         return [];
      }
      return this._elements.splice(fromIndex,toIndex - fromIndex + 1);
   }
   function indexOf(obj)
   {
      var _loc2_ = 0;
      while(_loc2_ < this._elements.length)
      {
         if(this._elements[_loc2_] == obj)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function appendList(list, index)
   {
      this.appendAll(list.toArray(),index);
   }
   function pop()
   {
      if(this.size() > 0)
      {
         return this._elements.pop();
      }
      return undefined;
   }
   function shift()
   {
      if(this.size() > 0)
      {
         return this._elements.shift();
      }
      return undefined;
   }
   function lastIndexOf(obj)
   {
      var _loc2_ = this._elements.length - 1;
      while(_loc2_ >= 0)
      {
         if(this._elements[_loc2_] == obj)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ - 1;
      }
      return -1;
   }
   function contains(obj)
   {
      return this.indexOf(obj) >= 0;
   }
   function first()
   {
      return this._elements[0];
   }
   function last()
   {
      return this._elements[this._elements.length - 1];
   }
   function size()
   {
      return this._elements.length;
   }
   function setElementAt(index, element)
   {
      this.replaceAt(index,element);
   }
   function getSize()
   {
      return this.size();
   }
   function clear()
   {
      if(!this.isEmpty())
      {
         this._elements.splice(0);
         this._elements = new Array();
      }
   }
   function clone(Void)
   {
      var _loc3_ = new org.aswing.util.Vector();
      var _loc2_ = 0;
      while(_loc2_ < this._elements.length)
      {
         _loc3_.append(this._elements[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      return _loc3_;
   }
   function isEmpty()
   {
      if(this._elements.length > 0)
      {
         return false;
      }
      return true;
   }
   function toArray()
   {
      return this._elements.concat();
   }
   function subArray(startIndex, length)
   {
      return this._elements.slice(startIndex,Math.min(startIndex + length,this.size()));
   }
   function sort(compare, options)
   {
      return this._elements.sort(compare,options);
   }
   function sortOn(key, options)
   {
      return this._elements.sortOn(key,options);
   }
   function toString(Void)
   {
      return "Vector : " + this._elements.toString();
   }
}
