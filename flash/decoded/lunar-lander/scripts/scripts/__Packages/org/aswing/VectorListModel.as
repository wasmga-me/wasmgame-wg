class org.aswing.VectorListModel extends org.aswing.AbstractListModel implements org.aswing.util.List, org.aswing.MutableListModel
{
   var array;
   var fireContentsChanged;
   var fireIntervalAdded;
   var fireIntervalRemoved;
   function VectorListModel(array)
   {
      super();
      if(array == undefined)
      {
         this.array = new Array();
      }
      else
      {
         this.array = array;
      }
   }
   function §get§(i)
   {
      return this.array[i];
   }
   function getElementAt(i)
   {
      return eval(i);
   }
   function append(obj, index)
   {
      if(index == undefined)
      {
         index = this.array.length;
         this.array.push(obj);
      }
      else
      {
         this.array.splice(index,0,obj);
      }
      this.fireIntervalAdded(this,index,index);
   }
   function replaceAt(index, element)
   {
      if(index < 0 || index >= this.size())
      {
         return null;
      }
      var _loc3_ = this.array[index];
      this.array[index] = element;
      this.fireContentsChanged(this,index,index,[_loc3_]);
      return _loc3_;
   }
   function appendAll(arr, index)
   {
      if(arr == undefined || arr.length <= 0)
      {
         return undefined;
      }
      if(index == undefined)
      {
         index = this.array.length;
      }
      var _loc4_;
      if(index == 0)
      {
         this.array = arr.concat(this.array);
      }
      else if(index == this.array.length)
      {
         this.array = this.array.concat(arr);
      }
      else
      {
         _loc4_ = this.array.splice(index);
         this.array = this.array.concat(arr);
         this.array = this.array.concat(_loc4_);
      }
      this.fireIntervalAdded(this,index,index + arr.length - 1);
   }
   function valueChanged(obj)
   {
      this.valueChangedAt(this.indexOf(obj));
   }
   function valueChangedAt(index)
   {
      if(index >= 0 && index < this.array.length)
      {
         this.fireContentsChanged(this,index,index,[]);
      }
   }
   function valueChangedRange(from, to)
   {
      this.fireContentsChanged(this,from,to,[]);
   }
   function removeAt(index)
   {
      if(index < 0 || index >= this.size())
      {
         return null;
      }
      var _loc3_ = this.array[index];
      this.array.splice(index,1);
      this.fireIntervalRemoved(this,index,index,[_loc3_]);
      return _loc3_;
   }
   function remove(obj)
   {
      var _loc2_ = this.indexOf(obj);
      if(_loc2_ >= 0)
      {
         return this.removeAt(_loc2_);
      }
      return null;
   }
   function removeRange(fromIndex, toIndex)
   {
      var _loc4_;
      if(this.array.length > 0)
      {
         fromIndex = Math.max(0,fromIndex);
         toIndex = Math.min(toIndex,this.array.length - 1);
         if(fromIndex > toIndex)
         {
            return [];
         }
         _loc4_ = this.array.splice(fromIndex,toIndex - fromIndex + 1);
         this.fireIntervalRemoved(this,fromIndex,toIndex,_loc4_);
         return _loc4_;
      }
      return [];
   }
   function removeElementAt(index)
   {
      this.removeAt(index);
   }
   function insertElementAt(item, index)
   {
      this.append(item,index);
   }
   function indexOf(obj)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.array.length)
      {
         if(this.array[_loc2_] == obj)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function contains(obj)
   {
      return this.indexOf(obj) >= 0;
   }
   function appendList(list, index)
   {
      this.appendAll(list.toArray(),index);
   }
   function pop()
   {
      if(this.size() > 0)
      {
         return this.removeAt(this.size() - 1);
      }
      return undefined;
   }
   function shift()
   {
      if(this.size() > 0)
      {
         return this.removeAt(0);
      }
      return undefined;
   }
   function first()
   {
      return this.array[0];
   }
   function last()
   {
      return this.array[this.array.length - 1];
   }
   function size()
   {
      return this.array.length;
   }
   function isEmpty()
   {
      return this.array.length <= 0;
   }
   function getSize()
   {
      return this.size();
   }
   function clear()
   {
      var _loc2_ = this.size() - 1;
      var _loc3_;
      if(_loc2_ >= 0)
      {
         _loc3_ = this.toArray();
         this.array.splice(0);
         this.fireIntervalRemoved(this,0,_loc2_,_loc3_);
      }
   }
   function toArray()
   {
      return this.array.concat();
   }
   function subArray(startIndex, length)
   {
      if(this.size() == 0 || length <= 0)
      {
         return new Array();
      }
      return this.array.slice(startIndex,Math.min(startIndex + length,this.size()));
   }
   function sort(compare, options)
   {
      var _loc2_ = this.array.sort(compare,options);
      this.fireContentsChanged(this,0,this.array.length - 1,[]);
      return _loc2_;
   }
   function sortOn(key, options)
   {
      var _loc2_ = this.array.sortOn(key,options);
      this.fireContentsChanged(this,0,this.array.length - 1,[]);
      return _loc2_;
   }
   function toString()
   {
      return "VectorListModel : " + this.array.toString();
   }
}
