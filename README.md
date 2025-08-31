# Flight Plan

In importer/exporter of the data files in the 2008
Nintendo DS title Air Traffic Chaos.
To get to the data files use the command `dsd extract` with the tool 
[ds-decomp](https://github.com/AetiasHax/ds-decomp).


# Example Files

Here are snippets from the data files.
Radio messages from `approach_rjff_1.dat`, from the games first stage, Fukuoka.

```
$03:-&
	@[航空機]:@[航空機], maintain current position.>;
	@[ﾚｰﾀﾞｰ]:@[航空機] 3000 at OKINO.$s3;
$04:-&
	@[航空機]:Approach, @[航空機], We hold OKINO at 3000.$s3>;
	@[ﾚｰﾀﾞｰ]:@[航空機], Continue hold.$s2;
$05:-&
	@[ﾚｰﾀﾞｰ]:@[航空機], Cleared for ILS Runway 16 approach, Contact Tower 118.4.>;
	@[航空機]:Cleared for ILS Runway 16 approach, Will contact Tower, @[航空機].$s5;
$05:-&
	@[ﾚｰﾀﾞｰ]:@[航空機], Cleared for ILS Runway 16 approach then circle to Runway 34, Contact Tower 118.4.>;
	@[航空機]:Cleared for ILS Runway 16 approach, circle to Runway 34, Will contact Tower 118.4.;
```

The games’ first scenario, `traffic_rjff_1.dat`

```
@10:09,@10:09,@--:--,393216,0,全日本航空,All Japan,APA,Matsuyama,334,Matsuyama,335,16973824,24906687,6574130,0
@9:29,@9:29,@--:--,524288,1966400,-,-,-,-,0,-,0,0,0,0,0
@9:44,@10:29,@0:00,65536,0,ICﾎﾛﾝ航空,Holon Air,ICH,Okinawa,1476,Okinawa,1477,17563648,23596423,23351346,0
@9:59,@10:44,@0:00,65536,0,ｼﾞｬﾊﾟﾝ航空,Japanlines,JNL,Kagoshima,62,Kagoshima,63,458752,21630787,23351346,0
@10:00,@10:00,@0:00,524288,1966380,-,-,-,-,0,-,0,0,0,0,0
```

And message types in `selectname_rjff_1.dat`

```
$13,離陸許可,,100
$14,離陸待機,,0
$15,ﾃﾞｨﾊﾟｰﾁｬｰ引継,,100
$16,ﾗﾝｳｪｲ16[着陸],A,100
$17,ﾗﾝｳｪｲ34[着陸],A,100
$18,ｽﾎﾟｯﾄ3,A,100
$19,ｽﾎﾟｯﾄ12,A,100
$20,ｽﾎﾟｯﾄ17,A,100
```

All the Japanese in these files are encoded as Shift-JIS, so a part of this
code is to marshall between that and UTF-8.




# Editable Format

The file format used for exported files is [ron](https://docs.rs/ron/latest/ron/).

